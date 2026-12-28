//! Plays the sound of the world: a thread of its own that makes samples as
//! the loudspeaker asks for them. Only under Windows; elsewhere the sound is
//! made for files alone (`dev -- sound`).

use std::sync::{Arc, Mutex};
use tc_worldgen::sound::{Clap, Heard, Step};

pub const RATE: u32 = 48_000;

/// What the world tells the thread.
#[derive(Default)]
struct Told {
    heard: Heard,
    claps: Vec<Clap>,
    steps: Vec<Step>,
    volume: f32,
    ends: bool,
}

/// A loudspeaker. Silent, and no trouble, where there is none.
pub struct Speaker {
    told: Arc<Mutex<Told>>,
}

impl Speaker {
    pub fn new() -> Self {
        let told = Arc::new(Mutex::new(Told::default()));
        #[cfg(windows)]
        {
            let told = told.clone();
            let run = std::thread::Builder::new().name("sound".into());
            if let Err(e) = run.spawn(move || {
                if let Err(e) = play(&told) {
                    tracing::warn!("No sound: {e}");
                }
            }) {
                tracing::warn!("No sound: {e}");
            }
        }
        Self { told }
    }

    /// Someone's foot came down.
    pub fn tread(&self, step: Step) {
        if let Ok(mut told) = self.told.lock()
            && told.steps.len() < 8
        {
            told.steps.push(step);
        }
    }

    /// `volume` from 0 to 1.
    pub fn tell(&self, heard: Heard, claps: Vec<Clap>, volume: f32) {
        if let Ok(mut told) = self.told.lock() {
            told.heard = heard;
            // (Where nobody takes them they may not pile up.)
            if told.claps.len() < 32 {
                told.claps.extend(claps);
            }
            told.volume = volume;
        }
    }
}

impl Default for Speaker {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        if let Ok(mut told) = self.told.lock() {
            told.ends = true;
        }
    }
}

#[cfg(windows)]
fn play(told: &Mutex<Told>) -> Result<(), String> {
    use tc_worldgen::sound::Ensemble;
    use windows::Win32::Media::Audio::{
        CALLBACK_NULL, HWAVEOUT, WAVE_FORMAT_PCM, WAVE_MAPPER, WAVEFORMATEX, WAVEHDR, WHDR_DONE,
        waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
        waveOutWrite,
    };
    /// Samples in a piece, and pieces under way: a tenth of a second in all.
    const PIECE: usize = 960;
    const PIECES: usize = 5;
    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 2,
        nSamplesPerSec: RATE,
        nAvgBytesPerSec: RATE * 4,
        nBlockAlign: 4,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    let mut out = HWAVEOUT::default();
    // SAFETY: `out` and `format` are valid for the length of the call.
    let code = unsafe {
        waveOutOpen(
            Some(&mut out),
            WAVE_MAPPER,
            &format,
            None,
            None,
            CALLBACK_NULL,
        )
    };
    if code != 0 {
        return Err(format!("the sound device says {code}"));
    }
    let size = size_of::<WAVEHDR>() as u32;
    let mut samples = vec![vec![0i16; PIECE * 2]; PIECES];
    // (The driver's own type may lie anywhere; the flags are to be read whole.)
    #[repr(align(16))]
    struct Head(WAVEHDR);
    let mut heads: Vec<Head> = samples
        .iter_mut()
        .map(|s| {
            Head(WAVEHDR {
                lpData: windows::core::PSTR(s.as_mut_ptr().cast()),
                dwBufferLength: (PIECE * 4) as u32,
                ..Default::default()
            })
        })
        .collect();
    let mut wrong = 0;
    for head in &mut heads {
        // SAFETY: the head and the samples it points to live, unmoved, until
        // after they are unprepared below.
        wrong |= unsafe { waveOutPrepareHeader(out, &mut head.0, size) };
        head.0.dwFlags |= WHDR_DONE;
    }
    let mut ensemble = Ensemble::new(RATE);
    let mut made = vec![[0.0f32; 2]; PIECE];
    let mut volume = 0.0f32;
    'play: while wrong == 0 {
        for k in 0..PIECES {
            // SAFETY: the driver writes the flags; they are read as such.
            let flags = unsafe { std::ptr::read_volatile(&raw const heads[k].0.dwFlags) };
            if flags & WHDR_DONE == 0 {
                continue;
            }
            let (heard, claps, steps, to) = match told.lock() {
                Ok(mut t) if !t.ends => (
                    t.heard,
                    std::mem::take(&mut t.claps),
                    std::mem::take(&mut t.steps),
                    t.volume,
                ),
                _ => break 'play,
            };
            for clap in claps {
                ensemble.clap(clap, heard.air);
            }
            for step in steps {
                ensemble.step(step, heard.air);
            }
            if to > 0.0 || volume > 1.0e-3 {
                ensemble.fill(&mut made, &heard);
            } else {
                made.fill([0.0; 2]);
            }
            for (s, two) in made.iter().zip(samples[k].chunks_exact_mut(2)) {
                volume += (to - volume) * 0.0005;
                for (from, to) in s.iter().zip(two) {
                    *to = (from * volume * 32_000.0) as i16;
                }
            }
            heads[k].0.dwFlags &= !WHDR_DONE;
            // SAFETY: prepared above, done playing, and written in full.
            wrong |= unsafe { waveOutWrite(out, &mut heads[k].0, size) };
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    // SAFETY: nothing plays after the reset, and then the heads may go.
    unsafe {
        waveOutReset(out);
        for head in &mut heads {
            waveOutUnprepareHeader(out, &mut head.0, size);
        }
        waveOutClose(out);
    }
    if wrong == 0 {
        Ok(())
    } else {
        Err(format!("the sound device says {wrong}"))
    }
}

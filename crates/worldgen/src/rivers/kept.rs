//! Rivers kept on disk. To lay them takes long; to read them again does not.
//!
//! A file belongs to one world made by one version of the program. Its name
//! is a number drawn from everything the rivers hang on: seed, size, sea,
//! pull, version, and the height of the land at some hundred places, so that
//! a changed world is not given old rivers. At its end stands a number over
//! all that is in it. A file that is not whole, or not this world's, is
//! passed over, and the rivers are laid anew.

use super::lakes::Shore;
use super::{Country, Knot, Lake, Rivers};
use crate::terrain::Planet;
use glam::DVec3;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Raise it when rivers are laid otherwise, or written otherwise.
const LAID: u64 = 2;
const HEAD: &[u8; 8] = b"TCRIVERS";
/// So many worlds' rivers are kept; those not used for longest go.
const MOST: usize = 4;

static FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// The folder, if there is one. What else of a world is dear to make is kept
/// there too (`atlas.rs`).
pub(crate) fn folder() -> Option<PathBuf> {
    FOLDER.get().cloned()
}

/// From here on rivers are kept in this folder. Without it none are kept.
pub fn keep_in(folder: PathBuf) {
    let _ = FOLDER.set(folder);
}

/// A number over bytes, eight at a time.
pub(crate) fn sum(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eights = bytes.chunks_exact(8);
    for b in &mut eights {
        let v = u64::from_le_bytes(b.try_into().expect("eight bytes"));
        h = (h ^ v).wrapping_mul(0x0100_0000_01b3).rotate_left(29);
    }
    for b in eights.remainder() {
        h = (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    }
    h ^ (h >> 31)
}

/// What the rivers of a world hang on, as one number.
pub(crate) fn belongs(planet: &Planet) -> u64 {
    let mut all: Vec<u8> = Vec::new();
    let mut put = |v: u64| all.extend(v.to_le_bytes());
    put(LAID);
    put(u64::from(crate::GENERATOR_VERSION));
    put(planet.seed);
    for v in [planet.radius, planet.sea, planet.gravity] {
        put(v.to_bits());
    }
    const PLACES: u32 = 160;
    for k in 0..PLACES {
        let y = 1.0 - (2.0 * f64::from(k) + 1.0) / f64::from(PLACES);
        // (Steps between places, and no sines: these may differ by a hair
        // from one computer to the next.)
        let turn = (0.618_033_988_749_895 * f64::from(k)).fract() * 4.0;
        let (side, on) = (turn.floor(), turn.fract() * 2.0 - 1.0);
        let (x, z) = match side as u32 {
            0 => (1.0, on),
            1 => (-on, 1.0),
            2 => (-1.0, -on),
            _ => (on, -1.0),
        };
        let d = crate::cube::unit(DVec3::new(x, 2.0 * y, z));
        // (As the land was while they were laid: see `Planet::as_at_first`.)
        let (height, hard) = planet.as_at_first(|| {
            let height = planet.unwatered(d, 400.0).value;
            (height, planet.beds(d, 400.0).at(height).hard)
        });
        put(height.to_bits());
        put(hard.to_bits());
    }
    sum(&all)
}

/// Puts a file into the folder, and lets the oldest of its sort go when there
/// are too many.
pub(crate) fn put_down(folder: &Path, file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    // Written beside it and then put in its place, so that nobody ever meets
    // half a file.
    let beside = file.with_extension(format!("{}.part", std::process::id()));
    let written = std::fs::File::create(&beside).and_then(|mut f| {
        f.write_all(bytes)?;
        f.sync_all()
    });
    if let Err(e) = written.and_then(|()| std::fs::rename(&beside, file)) {
        let _ = std::fs::remove_file(&beside);
        return Err(e);
    }
    let mut kept: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(folder)?
        .flatten()
        .filter(|e| e.path().extension() == file.extension())
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .filter(|k| k.1 != file)
        .collect();
    kept.sort();
    while kept.len() >= MOST {
        let _ = std::fs::remove_file(kept.remove(0).1);
    }
    Ok(())
}

/// Numbers that belong to a world and are dear to work out: read from the
/// folder, or made now and kept there. `head` is all that they hang on. A file
/// that is not whole, or begins otherwise, is passed over.
pub fn numbers(
    sort: &str,
    head: Vec<u8>,
    count: usize,
    make: impl FnOnce() -> Vec<f32>,
) -> Vec<f32> {
    let Some(folder) = folder() else {
        return make();
    };
    let file = folder.join(format!("{:016x}.{sort}", sum(&head)));
    let read = || -> Option<Vec<f32>> {
        let bytes = std::fs::read(&file).ok()?;
        let (body, last) = bytes.split_last_chunk::<8>()?;
        let own = body.strip_prefix(&head[..])?;
        if u64::from_le_bytes(*last) != sum(body) || own.len() != count * 4 {
            return None;
        }
        Some(
            (own.as_chunks::<4>().0.iter())
                .map(|b| f32::from_le_bytes(*b))
                .collect(),
        )
    };
    if let Some(own) = read() {
        // Used now: so another goes first when there are too many.
        if let Ok(f) = std::fs::File::options().append(true).open(&file) {
            let _ = f.set_modified(std::time::SystemTime::now());
        }
        return own;
    }
    let own = make();
    let mut bytes = head;
    bytes.reserve(count * 4 + 8);
    for v in &own {
        bytes.extend(v.to_le_bytes());
    }
    let last = sum(&bytes);
    bytes.extend(last.to_le_bytes());
    // That it cannot be kept (a full disk) is no reason to stop.
    let _ = put_down(&folder, &file, &bytes);
    own
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (own, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*own)
    }
    fn whole(&mut self) -> Option<u64> {
        self.take().map(u64::from_le_bytes)
    }
    fn small(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }
    fn part(&mut self) -> Option<f64> {
        self.take().map(f64::from_le_bytes)
    }
    fn place(&mut self) -> Option<DVec3> {
        Some(DVec3::new(self.part()?, self.part()?, self.part()?))
    }
    /// How many things of so many bytes follow. Never more than there can be.
    fn many(&mut self, each: usize) -> Option<usize> {
        let many = usize::try_from(self.whole()?).ok()?;
        (many.checked_mul(each)? <= self.0.len()).then_some(many)
    }
}

impl Rivers {
    /// The rivers of a world: read from disk if they are kept there, or laid
    /// now, and then kept if a folder is set.
    pub(crate) fn of(planet: &Planet) -> Self {
        // The builds' tests ask for the same world dozens of times. They name
        // a folder here; what is in it is checked as any other.
        let asked = std::env::var_os("TC_RIVERS").map(PathBuf::from);
        Self::from_folder(
            planet,
            asked.as_deref().or(FOLDER.get().map(PathBuf::as_path)),
        )
    }

    pub(super) fn from_folder(planet: &Planet, folder: Option<&Path>) -> Self {
        let lay = || {
            Self::new(
                planet,
                &crate::drainage::Drainage::new(planet, super::LEVEL),
            )
        };
        let Some(folder) = folder else {
            return lay();
        };
        // One at a time: whoever comes while a world's rivers are being laid
        // had better wait and read them.
        static LAYING: Mutex<()> = Mutex::new(());
        let _alone = LAYING.lock().unwrap_or_else(|e| e.into_inner());
        let belongs = belongs(planet);
        let file = folder.join(format!("{belongs:016x}.rivers"));
        if let Some(rivers) = std::fs::read(&file)
            .ok()
            .and_then(|bytes| Self::read(planet, belongs, &bytes))
        {
            // Used now: so another goes first when there are too many.
            if let Ok(f) = std::fs::File::options().append(true).open(&file) {
                let _ = f.set_modified(std::time::SystemTime::now());
            }
            return rivers;
        }
        let rivers = lay();
        // That they cannot be kept (a full disk) is no reason to stop.
        let _ = rivers.keep(folder, &file, belongs);
        rivers
    }

    fn keep(&self, folder: &Path, file: &Path, belongs: u64) -> std::io::Result<()> {
        put_down(folder, file, &self.written(belongs))
    }

    fn written(&self, belongs: u64) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.knots.len() * 90 + self.near.len() * 4 + 4096);
        out.extend(HEAD);
        out.extend(belongs.to_le_bytes());
        let parts = |out: &mut Vec<u8>, of: &[f64]| {
            for v in of {
                out.extend(v.to_le_bytes());
            }
        };
        parts(&mut out, &self.moved);
        out.extend((self.knots.len() as u64).to_le_bytes());
        for k in &self.knots {
            let c = &k.here;
            parts(
                &mut out,
                &[
                    k.at.x, k.at.y, k.at.z, k.level, k.flow, c.hard, c.mud, c.laid, c.dry, k.least,
                ],
            );
            out.extend(k.up.to_le_bytes());
            out.extend(k.down.to_le_bytes());
            out.push(u8::from(k.lake));
        }
        out.extend((self.lakes.len() as u64).to_le_bytes());
        for l in &self.lakes {
            parts(&mut out, &[l.level, l.deep, l.area, l.at.x, l.at.y, l.at.z]);
        }
        // Maps in the order of their keys, so that the same rivers are
        // always the same file.
        let mut shores: Vec<_> = self.shores.iter().collect();
        shores.sort_by_key(|s| *s.0);
        out.extend((shores.len() as u64).to_le_bytes());
        for (cell, s) in shores {
            out.extend(cell.to_le_bytes());
            out.extend(s.lake.to_le_bytes());
            out.push(u8::from(s.wet));
        }
        let mut cells: Vec<_> = self.cells.iter().collect();
        cells.sort_by_key(|c| c.1.0);
        out.extend((cells.len() as u64).to_le_bytes());
        for (cell, (_, many)) in cells {
            out.extend(cell.to_le_bytes());
            out.extend(many.to_le_bytes());
        }
        out.extend((self.near.len() as u64).to_le_bytes());
        for n in &self.near {
            out.extend(n.to_le_bytes());
        }
        let sum = sum(&out);
        out.extend(sum.to_le_bytes());
        out
    }

    fn read(planet: &Planet, belongs: u64, bytes: &[u8]) -> Option<Self> {
        let (body, last) = bytes.split_last_chunk::<8>()?;
        if u64::from_le_bytes(*last) != sum(body) {
            return None;
        }
        let mut r = Reader(body);
        if r.take::<8>()? != *HEAD || r.whole()? != belongs {
            return None;
        }
        let moved = [r.part()?, r.part()?, r.part()?];
        let many = r.many(89)?;
        let mut knots = Vec::with_capacity(many);
        for _ in 0..many {
            let (at, level, flow) = (r.place()?, r.part()?, r.part()?);
            let here = Country {
                hard: r.part()?,
                mud: r.part()?,
                laid: r.part()?,
                dry: r.part()?,
            };
            let least = r.part()?;
            let (up, down) = (r.small()?, r.small()?);
            if up as usize >= many || down as usize >= many {
                return None;
            }
            knots.push(Knot {
                at,
                level,
                flow,
                up,
                down,
                here,
                least,
                lake: r.take::<1>()?[0] == 1,
            });
        }
        let many = r.many(48)?;
        let mut lakes = Vec::with_capacity(many);
        for _ in 0..many {
            lakes.push(Lake {
                level: r.part()?,
                deep: r.part()?,
                area: r.part()?,
                at: r.place()?,
            });
        }
        let many = r.many(9)?;
        let mut shores = HashMap::with_capacity(many);
        for _ in 0..many {
            let (cell, lake) = (r.small()?, r.small()?);
            let wet = r.take::<1>()?[0] == 1;
            if lake as usize >= lakes.len() {
                return None;
            }
            shores.insert(cell, Shore { lake, wet });
        }
        let many = r.many(8)?;
        let mut cells = HashMap::with_capacity(many);
        let mut from = 0u32;
        for _ in 0..many {
            let (cell, own) = (r.small()?, r.small()?);
            cells.insert(cell, (from, own));
            from = from.checked_add(own)?;
        }
        let many = r.many(4)?;
        if from as usize != many {
            return None;
        }
        let mut near = Vec::with_capacity(many);
        for _ in 0..many {
            let k = r.small()?;
            if k as usize >= knots.len() {
                return None;
            }
            near.push(k);
        }
        let mut rivers = Self::without_any(planet);
        rivers.moved = moved;
        rivers.knots = knots;
        rivers.lakes = lakes;
        rivers.shores = shores;
        rivers.cells = cells;
        rivers.near = near;
        r.0.is_empty().then_some(rivers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rivers::tests::earth;

    #[test]
    fn rivers_from_disk_are_the_rivers_that_were_laid() {
        let planet = earth();
        let laid = planet.rivers().unwrap();
        let name = belongs(planet);
        let mut bytes = laid.written(name);
        println!("{:.0} MB", bytes.len() as f64 / 1.0e6);
        let clock = std::time::Instant::now();
        let read = Rivers::read(planet, name, &bytes).expect("a whole file");
        println!("read in {:.2} s", clock.elapsed().as_secs_f64());
        assert!(read.written(name) == bytes, "not the same rivers");
        for k in (0..laid.knots.len()).step_by(4001) {
            let d = laid.knots[k].at.normalize();
            let land = [crate::field::Field::constant(laid.knots[k].level + 20.0); 2];
            let (a, b) = (
                laid.carve(planet, d, 5.0, land, 0.0),
                read.carve(planet, d, 5.0, land, 0.0),
            );
            assert_eq!(a.0[0].value, b.0[0].value);
            assert_eq!(a.1, b.1);
        }
        // Not another world's, not cut short, not damaged.
        assert!(Rivers::read(planet, name ^ 1, &bytes).is_none());
        assert!(Rivers::read(planet, name, &bytes[..bytes.len() - 100]).is_none());
        assert!(Rivers::read(planet, name, &[]).is_none());
        let middle = bytes.len() / 2;
        bytes[middle] ^= 4;
        assert!(Rivers::read(planet, name, &bytes).is_none());
    }

    #[test]
    fn a_file_belongs_to_one_world() {
        let planet = earth();
        assert_eq!(belongs(planet), belongs(planet));
        assert_ne!(belongs(planet), belongs(&planet.with_sea(5.0)));
        // Lava still to come does not change it.
        let later = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        later.set_years(4000.0);
        assert_eq!(belongs(planet), belongs(&later));
    }

    #[test]
    fn a_damaged_file_is_laid_anew_and_few_are_kept() {
        let planet = earth();
        let laid = planet.rivers().unwrap();
        let folder = std::env::temp_dir().join(format!("tc-rivers-{}", std::process::id()));
        let name = belongs(planet);
        for other in 0..6u64 {
            let file = folder.join(format!("{other:016x}.rivers"));
            laid.keep(&folder, &file, name).unwrap();
        }
        let many = || std::fs::read_dir(&folder).unwrap().count();
        assert_eq!(many(), MOST);
        let file = folder.join(format!("{name:016x}.rivers"));
        laid.keep(&folder, &file, name).unwrap();
        let clock = std::time::Instant::now();
        let read = Rivers::from_folder(planet, Some(&folder));
        println!("from disk in {:.2} s", clock.elapsed().as_secs_f64());
        assert_eq!(read.count(), laid.count());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}

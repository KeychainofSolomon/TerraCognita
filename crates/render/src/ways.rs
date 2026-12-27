//! Several ways to tell the graphics card the same thing.
//!
//! The ground is drawn from tables. How a card likes to read a table differs
//! between cards and between graphics systems, by a factor of two and more,
//! and cannot be told without trying. All ways draw the same picture; the
//! benchmark times them.

/// What the drawing code is told about the ground.
#[derive(Clone, Debug)]
pub struct GroundText {
    /// The tables of covers, zones and liquids.
    pub tables: String,
    /// The sums over the whole table of covers, written out row by row.
    pub amounts: String,
    pub seats: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Way {
    /// Each pixel keeps the tables with itself, instead of reading them from
    /// the card's memory.
    pub own_tables: bool,
    /// The sums over all covers are written out row by row, not as loops.
    pub written_out: bool,
    /// The graphics library adds a guard against loops that never end.
    pub guarded: bool,
}

const fn way(own_tables: bool, written_out: bool, guarded: bool) -> Way {
    Way {
        own_tables,
        written_out,
        guarded,
    }
}

/// (There were two more, with a guard on every loop. Nothing used them but
/// the benchmark, and the compiler of Direct3D 12 took hours over them as
/// often as the ground's shader grew: CHANGELOG, 26 December 2026.)
pub const WAYS: [(&str, Way); 4] = [
    ("Own tables, loops", way(true, false, false)),
    ("Tables in memory, loops", way(false, false, false)),
    ("Own tables, written out", way(true, true, false)),
    ("Tables in memory, written out", way(false, true, false)),
];

impl Way {
    /// How the program draws on a given graphics system: the fastest way
    /// that the benchmark has found there. None is guarded, since every loop
    /// of these shaders counts up to a fixed end.
    ///
    /// Measured on a Radeon RX 9060 XT (CHANGELOG, 25 December 2026): on
    /// Direct3D 12 the written-out sums draw the ground in 6.7 ms where the
    /// guarded loops take 15.5; on Vulkan the loops without a guard take 6.3
    /// against 7.5. One card only: to be measured on others.
    pub const fn usual_on(system: wgpu::Backend) -> Self {
        match system {
            wgpu::Backend::Dx12 => way(true, true, false),
            _ => way(true, false, false),
        }
    }

    /// `planet.wgsl` in this way of drawing.
    pub fn shader(self, source: &str, ground: &GroundText) -> String {
        let mut text = source.to_string();
        if self.written_out {
            text = between(&text, "amounts", &ground.amounts);
            text = between(&text, "seats", &ground.seats);
        }
        if !self.own_tables {
            return text;
        }
        // Where a function says that it reads tables, it makes its own copy.
        let mut out = String::new();
        for line in text.lines() {
            let reads = line
                .trim()
                .strip_prefix("// Reads: ")
                .and_then(|l| l.strip_suffix('.'));
            match reads {
                Some(names) => {
                    for name in names.split(' ') {
                        out += &format!("    var own_{name} = {};\n", name.to_uppercase());
                    }
                }
                None => {
                    out += &line.replace("tables.", "own_");
                    out.push('\n');
                }
            }
        }
        out
    }
}

/// Puts `new` in the place of what stands between the marks `// [name` and
/// `// name]`.
fn between(text: &str, name: &str, new: &str) -> String {
    let (before, rest) = text
        .split_once(&format!("// [{name}\n"))
        .expect("the mark is in the shader");
    let (_, after) = rest
        .split_once(&format!("// {name}]\n"))
        .expect("the mark is in the shader");
    format!("{before}\n{new}{after}")
}

//! The shaders as Vulkan wants them. They are written in GLSL and translated beforehand by Khronos' own
//! `glslangValidator`, so that nobody who plays has to have it. What comes out lies in `shaders/vulkan.bin`,
//! each under a number worked out from what it was translated from: if a shader is changed and not translated again, it is
//! simply not found, and a test says so.
//!
//! `cargo test --release -p ink -- --ignored translate`
//!
//! What a shader is told by name (`uniform`) lies in one block for each of the two halves of a program. Where in it is
//! read out of the shader itself.
use std::collections::HashMap;

static PACK: &[u8] = include_bytes!("../../shaders/vulkan.bin");
fn number(t: &str) -> u64 {
    t.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}
/// The constants a level of quality puts into a shader (`const float uWater=2.;`) are told to Vulkan when the program is
/// made instead, so that one translation is enough for all of them. Gives the text without them, and what they are.
fn level(src: &str) -> (String, Vec<f32>) {
    let mut n = Vec::new();
    let text = src.lines().map(|l| match l.strip_prefix("const float u").and_then(|l| l.strip_suffix(';')) {
        Some(l) => l.split(',').enumerate().map(|(i, c)| {
            let (name, v) = c.trim().trim_start_matches('u').split_once('=').unwrap();
            n.push(v.trim_end_matches('.').parse().unwrap());
            format!("layout(constant_id={i}) const float u{name}=0.;")
        }).collect::<Vec<_>>().join(" "),
        None => l.to_string(),
    } + "\n").collect();
    (text, n)
}
/// What is given to the translator. Depth goes from nought to one here, and from minus one to one in the matrices the engine works with. On Windows git ends
/// the lines in another way, and it has to be the same text all the same: that is what a translation is found by.
fn text(src: &str, vertex: bool) -> String {
    let src = src.replace('\r', "");
    if vertex {
        format!("#version 450\n{}\nvoid main(){{ main_(); gl_Position.z=(gl_Position.z+gl_Position.w)*.5; }}\n", src.replacen("void main(){", "void main_(){", 1))
    } else {
        format!("#version 450\n{}", level(&src).0)
    }
}
fn find(src: &str, vertex: bool) -> Option<Vec<u32>> {
    let want = number(&text(src, vertex));
    let mut at = 0;
    while at + 12 <= PACK.len() {
        let key = u64::from_le_bytes(PACK[at..at + 8].try_into().unwrap());
        let n = u32::from_le_bytes(PACK[at + 8..at + 12].try_into().unwrap()) as usize * 4;
        if key == want {
            return Some(PACK[at + 12..at + 12 + n].chunks(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect());
        }
        at += 12 + n;
    }
    None
}
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub name: String,
    pub location: u32,
    /// Whole numbers and not fractions.
    pub whole: bool,
    /// Where the number of its location stands.
    word: usize,
}
pub struct Shader {
    pub words: Vec<u32>,
    pub inputs: Vec<Input>,
    outputs: Vec<Input>,
    /// The pictures it looks at, in order, and whether it compares depths in them.
    pub pictures: Vec<(String, bool)>,
    /// How large its block is, and where in it everything lies.
    pub size: usize,
    pub places: HashMap<String, usize>,
    pub constants: Vec<f32>,
}
#[derive(Clone, Debug)]
enum Type {
    Int,
    Float,
    Vector(u32, u32),
    Matrix(u32),
    Image(bool),
    Array(u32, u32),
    Struct(Vec<u32>),
    Pointer(u32),
}
impl Shader {
    pub fn new(name: &str, src: &str, vertex: bool) -> Result<Shader, String> {
        let words = find(src, vertex).ok_or(format!("the shader {name} has not been translated for Vulkan"))?;
        let mut s = Self::read(words, if vertex { 0 } else { 1 });
        s.constants = if vertex { Vec::new() } else { level(src).1 };
        Ok(s)
    }
    /// Reads what is in it, and gives the block and the pictures their places: the block of the first half at 0, that of
    /// the second at 1, and the pictures after them.
    fn read(mut w: Vec<u32>, block_at: u32) -> Shader {
        let string = |l: &[u32]| {
            let b: Vec<u8> = l.iter().flat_map(|w| w.to_le_bytes()).take_while(|b| *b != 0).collect();
            String::from_utf8_lossy(&b).into_owned()
        };
        let mut names: HashMap<u32, String> = HashMap::new();
        let mut members: HashMap<(u32, u32), (String, u32)> = HashMap::new();
        // where the number after each decoration stands
        let mut marks: HashMap<(u32, u32), usize> = HashMap::new();
        let mut types: HashMap<u32, Type> = HashMap::new();
        let mut numbers: HashMap<u32, u32> = HashMap::new();
        let mut vars: Vec<(u32, u32, u32)> = Vec::new();
        let mut at = 5;
        while at < w.len() {
            let (n, op) = ((w[at] >> 16) as usize, w[at] & 0xffff);
            let a = &w[at + 1..at + n];
            match op {
                5 => drop(names.insert(a[0], string(&a[1..]))),
                6 => members.entry((a[0], a[1])).or_default().0 = string(&a[2..]),
                71 => drop(marks.insert((a[0], a[1]), at + 3)),
                72 if a[2] == 35 => members.entry((a[0], a[1])).or_default().1 = a[3],
                21 => drop(types.insert(a[0], Type::Int)),
                22 => drop(types.insert(a[0], Type::Float)),
                23 => drop(types.insert(a[0], Type::Vector(a[1], a[2]))),
                24 => drop(types.insert(a[0], Type::Matrix(a[2]))),
                // whether it holds depths
                25 => drop(types.insert(a[0], Type::Image(a[3] == 1))),
                27 => drop(types.insert(a[0], types[&a[1]].clone())),
                28 => drop(types.insert(a[0], Type::Array(a[1], a[2]))),
                30 => drop(types.insert(a[0], Type::Struct(a[1..].to_vec()))),
                32 => drop(types.insert(a[0], Type::Pointer(a[2]))),
                43 => drop(numbers.insert(a[1], a[2])),
                59 => vars.push((a[1], a[0], a[2])),
                _ => {}
            }
            at += n;
        }
        fn size(t: u32, types: &HashMap<u32, Type>, numbers: &HashMap<u32, u32>) -> u32 {
            match &types[&t] {
                Type::Vector(_, n) => n * 4,
                Type::Matrix(n) => n * 16,
                Type::Array(of, n) => size(*of, types, numbers).next_multiple_of(16) * numbers[n],
                _ => 4,
            }
        }
        let mut s = Shader { words: Vec::new(), inputs: Vec::new(), outputs: Vec::new(), pictures: Vec::new(), size: 0, places: HashMap::new(), constants: Vec::new() };
        for (id, ty, class) in vars {
            let Some(Type::Pointer(of)) = types.get(&ty) else { continue };
            let Some(kind) = types.get(of) else { continue };
            let name = names.get(&id).cloned().unwrap_or_default();
            match (class, kind) {
                (1 | 3, t) => {
                    // what is built in has no place of its own
                    let Some(&word) = marks.get(&(id, 30)) else { continue };
                    let whole = matches!(t, Type::Int) || matches!(t, Type::Vector(k, _) if matches!(types[k], Type::Int));
                    let v = Input { name, location: w[word], whole, word };
                    if class == 1 { s.inputs.push(v) } else { s.outputs.push(v) }
                }
                (0, Type::Image(depth)) => {
                    w[marks[&(id, 33)]] = 2 + s.pictures.len() as u32;
                    s.pictures.push((name, *depth));
                }
                (2, Type::Struct(l)) => {
                    w[marks[&(id, 33)]] = block_at;
                    for (i, t) in l.iter().enumerate() {
                        let (name, at) = members[&(*of, i as u32)].clone();
                        s.size = s.size.max((at + size(*t, &types, &numbers)) as usize);
                        s.places.insert(name, at as usize);
                    }
                }
                _ => {}
            }
        }
        s.words = w;
        s
    }
    /// What the first half passes on has to be looked for by the second in the same place. In the text they go by name.
    pub fn follow(&mut self, first: &Shader) -> Result<(), String> {
        for i in &mut self.inputs {
            let o = first.outputs.iter().find(|o| o.name == i.name).ok_or(format!("nobody passes on {}", i.name))?;
            i.location = o.location;
            self.words[i.word] = o.location;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Renderer;
    #[test]
    fn every_shader_has_been_translated() {
        for (name, v, f) in Renderer::shaders() {
            let first = Shader::new(name, &v, true).unwrap_or_else(|e| panic!("{e}. Run: cargo test --release -p ink -- --ignored translate"));
            let mut second = Shader::new(name, &f, false).unwrap_or_else(|e| panic!("{e}. Run: cargo test --release -p ink -- --ignored translate"));
            second.follow(&first).unwrap();
            assert!(second.pictures.len() <= super::super::PICTURES && first.pictures.is_empty(), "{name} looks at too many pictures");
            assert!(first.size.max(second.size) <= super::super::BLOCK, "{name} is told too much");
        }
    }
    #[test]
    fn a_shader_is_found_however_its_lines_end() {
        for (name, v, f) in Renderer::shaders() {
            for (src, vertex) in [(v, true), (f, false)] {
                let unix = src.replace('\r', "");
                let there = find(&unix, vertex);
                assert!(there.is_some() && there == find(&unix.replace('\n', "\r\n"), vertex), "{name}");
                assert_eq!(level(&unix).1, level(&unix.replace('\n', "\r\n")).1, "{name}");
            }
        }
    }
    #[test]
    fn what_a_shader_is_told_is_where_it_looks_for_it() {
        let l = Renderer::shaders();
        let (_, v, f) = l.iter().find(|s| s.1.starts_with("#define SKIN") && s.0 == "scene").unwrap();
        let (v, f) = (Shader::new("scene", v, true).unwrap(), Shader::new("scene", f, false).unwrap());
        // a matrix after 96 others, four numbers of four, and one that takes up as much room as four
        assert!(v.places["uBones"] == 0 && v.places["uContact"] == 96 * 64 && v.size >= 96 * 64 + 4 * 16 + 64);
        assert_eq!(f.pictures.iter().map(|p| (p.0.as_str(), p.1)).collect::<std::collections::BTreeSet<_>>(), [("uFace", false), ("uGlow", false), ("uShadow", true)].into());
        assert_eq!(f.constants.len(), 3);
        assert!(v.inputs.iter().find(|i| i.name == "aBone").unwrap().whole);
        assert_eq!(level("a\nconst float uLighting=2., uSurfaces=6., uWater=0.;\nb").1, [2., 6., 0.]);
    }
    #[test]
    fn depth_is_fetched_and_never_sampled() {
        for (name, _, f) in Renderer::shaders() {
            assert!(!f.contains("texture(uDepth") && !f.contains("textureLod(uDepth"), "{name}: see `deep` in post.frag");
        }
    }
    /// Needs `glslangValidator`, from the package glslang-tools.
    #[test]
    #[ignore]
    fn translate() {
        let dir = std::env::temp_dir().join("eldoria-shaders");
        std::fs::create_dir_all(&dir).unwrap();
        let mut pack = Vec::new();
        let mut done = std::collections::HashSet::new();
        for (name, v, f) in Renderer::shaders() {
            for (src, vertex, end) in [(v, true, "vert"), (f, false, "frag")] {
                let t = text(&src, vertex);
                if !done.insert(number(&t)) {
                    continue;
                }
                let (from, to) = (dir.join(format!("{name}.{end}")), dir.join("out.spv"));
                std::fs::write(&from, &t).unwrap();
                // names are kept, since everything is found by them
                let o = std::process::Command::new("glslangValidator").args(["-V", "-R", "--aml", "--amb", "--target-env", "vulkan1.1", "-o"]).arg(&to).arg(&from).output().expect("glslangValidator is missing");
                assert!(o.status.success(), "{name}: {}", String::from_utf8_lossy(&o.stdout));
                let b = std::fs::read(&to).unwrap();
                pack.extend(number(&t).to_le_bytes());
                pack.extend((b.len() as u32 / 4).to_le_bytes());
                pack.extend(b);
            }
        }
        std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders/vulkan.bin"), &pack).unwrap();
        println!("{} shaders, {} kB", done.len(), pack.len() / 1024);
    }
}

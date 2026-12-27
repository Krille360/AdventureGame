//! OpenGL 3.3: the part of it the engine uses, and small wrappers for programs, meshes and textures.

use super::{Attr, Kind};
use crate::platform::Window;
use std::ffi::{c_char, c_int, c_void, CString};
use std::sync::OnceLock;

static BLIND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Whether nobody will ever see what is made here.
pub fn is_blind() -> bool {
    BLIND.load(std::sync::atomic::Ordering::Relaxed)
}
macro_rules! functions {
    ($($f:ident: $n:literal fn($($p:ident: $a:ty),*) $(-> $r:ty)?;)*) => {
        struct Table { $($f: extern "system" fn($($a),*) $(-> $r)?),* }
        static TABLE: OnceLock<Table> = OnceLock::new();
        /// Fetches every function from the driver. Has to run once, after the window has opened.
        pub fn load(w: &Window) -> Result<(), String> {
            $(let $f = w.proc_address($n); if $f.is_null() { return Err(format!("the graphics driver lacks {}", $n)) })*
            // Each pointer comes from the driver under the name of exactly this function.
            let _ = TABLE.set(unsafe { Table { $($f: std::mem::transmute::<*const c_void, extern "system" fn($($a),*) $(-> $r)?>($f)),* } });
            Ok(())
        }
        /// For a program that shows nothing: every function is there, and none of them does anything. Whoever makes
        /// something large only to have it drawn asks `is_blind` first.
        pub fn blind() {
            let _ = TABLE.set(Table { $($f: {
                extern "system" fn nothing($(_: $a),*) $(-> $r)? {
                    // a number or an address, and nought is good for both
                    unsafe { std::mem::zeroed() }
                }
                nothing
            }),* });
            BLIND.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        $(#[inline] #[allow(clippy::too_many_arguments)] pub fn $f($($p: $a),*) $(-> $r)? { (TABLE.get().expect("gl::load").$f)($($p),*) })*
    };
}
functions! {
    enable: "glEnable" fn(c: u32);
    get_string: "glGetString" fn(n: u32) -> *const c_char;
    disable: "glDisable" fn(c: u32);
    scissor: "glScissor" fn(x: c_int, y: c_int, w: c_int, h: c_int);
    clear: "glClear" fn(m: u32);
    clear_color: "glClearColor" fn(r: f32, g: f32, b: f32, a: f32);
    viewport: "glViewport" fn(x: c_int, y: c_int, w: c_int, h: c_int);
    depth_mask: "glDepthMask" fn(on: u8);
    depth_func: "glDepthFunc" fn(f: u32);
    blend_func: "glBlendFunc" fn(a: u32, b: u32);
    blend_separate: "glBlendFuncSeparate" fn(a: u32, b: u32, c: u32, d: u32);
    polygon_offset: "glPolygonOffset" fn(f: f32, u: f32);
    color_mask_i: "glColorMaski" fn(i: u32, r: u8, g: u8, b: u8, a: u8);
    gen_buffers: "glGenBuffers" fn(n: c_int, o: *mut u32);
    delete_buffers: "glDeleteBuffers" fn(n: c_int, o: *const u32);
    bind_buffer: "glBindBuffer" fn(t: u32, b: u32);
    buffer_data: "glBufferData" fn(t: u32, n: isize, p: *const c_void, usage: u32);
    gen_vertex_arrays: "glGenVertexArrays" fn(n: c_int, o: *mut u32);
    delete_vertex_arrays: "glDeleteVertexArrays" fn(n: c_int, o: *const u32);
    bind_vertex_array: "glBindVertexArray" fn(v: u32);
    enable_attrib: "glEnableVertexAttribArray" fn(i: u32);
    attrib: "glVertexAttribPointer" fn(i: u32, n: c_int, t: u32, norm: u8, stride: c_int, off: *const c_void);
    attrib_int: "glVertexAttribIPointer" fn(i: u32, n: c_int, t: u32, stride: c_int, off: *const c_void);
    divisor: "glVertexAttribDivisor" fn(i: u32, d: u32);
    draw_elements: "glDrawElements" fn(m: u32, n: c_int, t: u32, off: *const c_void);
    draw_elements_instanced: "glDrawElementsInstanced" fn(m: u32, n: c_int, t: u32, off: *const c_void, k: c_int);
    create_shader: "glCreateShader" fn(t: u32) -> u32;
    shader_source: "glShaderSource" fn(s: u32, n: c_int, p: *const *const c_char, len: *const c_int);
    compile_shader: "glCompileShader" fn(s: u32);
    get_shader: "glGetShaderiv" fn(s: u32, p: u32, o: *mut c_int);
    get_shader_log: "glGetShaderInfoLog" fn(s: u32, n: c_int, len: *mut c_int, o: *mut c_char);
    create_program: "glCreateProgram" fn() -> u32;
    attach_shader: "glAttachShader" fn(p: u32, s: u32);
    link_program: "glLinkProgram" fn(p: u32);
    get_program: "glGetProgramiv" fn(p: u32, q: u32, o: *mut c_int);
    get_program_log: "glGetProgramInfoLog" fn(s: u32, n: c_int, len: *mut c_int, o: *mut c_char);
    use_program: "glUseProgram" fn(p: u32);
    uniform_location: "glGetUniformLocation" fn(p: u32, n: *const c_char) -> c_int;
    uniform_1i: "glUniform1i" fn(l: c_int, v: c_int);
    uniform_1f: "glUniform1f" fn(l: c_int, v: f32);
    uniform_2f: "glUniform2f" fn(l: c_int, a: f32, b: f32);
    uniform_3f: "glUniform3f" fn(l: c_int, a: f32, b: f32, c: f32);
    uniform_4f: "glUniform4f" fn(l: c_int, a: f32, b: f32, c: f32, d: f32);
    uniform_4fv: "glUniform4fv" fn(l: c_int, n: c_int, p: *const f32);
    uniform_matrix: "glUniformMatrix4fv" fn(l: c_int, n: c_int, t: u8, p: *const f32);
    active_texture: "glActiveTexture" fn(t: u32);
    gen_textures: "glGenTextures" fn(n: c_int, o: *mut u32);
    delete_textures: "glDeleteTextures" fn(n: c_int, o: *const u32);
    bind_texture_raw: "glBindTexture" fn(t: u32, x: u32);
    tex_image: "glTexImage2D" fn(t: u32, l: c_int, i: c_int, w: c_int, h: c_int, b: c_int, f: u32, ty: u32, p: *const c_void);
    tex_sub: "glTexSubImage2D" fn(t: u32, l: c_int, x: c_int, y: c_int, w: c_int, h: c_int, f: u32, ty: u32, p: *const c_void);
    tex_param: "glTexParameteri" fn(t: u32, p: u32, v: c_int);
    generate_mipmap: "glGenerateMipmap" fn(t: u32);
    pixel_store: "glPixelStorei" fn(p: u32, v: c_int);
    gen_framebuffers: "glGenFramebuffers" fn(n: c_int, o: *mut u32);
    delete_framebuffers: "glDeleteFramebuffers" fn(n: c_int, o: *const u32);
    bind_framebuffer: "glBindFramebuffer" fn(t: u32, f: u32);
    framebuffer_texture: "glFramebufferTexture2D" fn(t: u32, a: u32, tt: u32, x: u32, l: c_int);
    check_framebuffer: "glCheckFramebufferStatus" fn(t: u32) -> u32;
    draw_buffers: "glDrawBuffers" fn(n: c_int, b: *const u32);
    read_pixels: "glReadPixels" fn(x: c_int, y: c_int, w: c_int, h: c_int, f: u32, t: u32, p: *mut c_void);
    gen_queries: "glGenQueries" fn(n: c_int, o: *mut u32);
    begin_query: "glBeginQuery" fn(t: u32, q: u32);
    end_query: "glEndQuery" fn(t: u32);
    get_query: "glGetQueryObjectuiv" fn(q: u32, what: u32, o: *mut u32);
    get_query_long: "glGetQueryObjectui64v" fn(q: u32, what: u32, o: *mut u64);
    get_integer: "glGetIntegerv" fn(what: u32, o: *mut c_int);
    get_error: "glGetError" fn() -> u32;
}
/// Some questions about how long it takes, one for each picture that may be on its way. Nobody waits for an answer.
#[derive(Default)]
struct Clock {
    asked: [u32; 6],
    /// Which one is next, and how many have been asked and not answered.
    at: usize,
    open: usize,
    running: bool,
    last: Option<f32>,
}
thread_local!(static CLOCK: std::cell::RefCell<Clock> = std::cell::RefCell::default());
const ELAPSED: u32 = 0x88BF;
pub fn clock_on() {
    CLOCK.with_borrow_mut(|c| {
        if c.asked[0] == 0 {
            gen_queries(6, c.asked.as_mut_ptr());
        }
        // the oldest first, as far as they have been answered
        while c.open > 0 {
            let q = c.asked[(c.at + 6 - c.open) % 6];
            let mut done = 0;
            get_query(q, 0x8867, &mut done);
            if done == 0 {
                break;
            }
            let mut t = 0;
            get_query_long(q, 0x8866, &mut t);
            // nothing takes no time at all: some drivers give nought and mean that they do not know
            c.last = (t > 0).then_some(t as f32 / 1e6);
            c.open -= 1;
        }
        if c.open < 6 {
            begin_query(ELAPSED, c.asked[c.at]);
            c.running = true;
        }
    });
}
pub fn clock_off() {
    CLOCK.with_borrow_mut(|c| if std::mem::take(&mut c.running) {
        end_query(ELAPSED);
        c.at = (c.at + 1) % 6;
        c.open += 1;
    });
}
pub fn took() -> Option<f32> {
    CLOCK.with_borrow(|c| c.last)
}
/// Only NVIDIA's own words for it say both how much there is and how much is left.
pub fn memory() -> Option<(u32, u32)> {
    let [all, left] = [0x9047, 0x9049].map(|what| {
        let mut n = -1;
        get_integer(what, &mut n);
        n
    });
    // a driver that has never heard of them says so, and has to be asked, or it says so the next time
    let known = get_error() == 0;
    // a card that is only made believe counts wrong, and says it has hundreds of thousands of them
    (known && (1 << 16..1 << 28).contains(&all) && (0..=all).contains(&left)).then(|| (all as u32 / 1024, (all - left) as u32 / 1024))
}
/// What draws: who made it, what it is and which version it speaks.
pub fn driver() -> String {
    [0x1F00, 0x1F01, 0x1F02].map(|n| {
        let p = get_string(n);
        // the driver keeps these for as long as the program runs
        if p.is_null() { "?".into() } else { unsafe { std::ffi::CStr::from_ptr(p) }.to_string_lossy().into_owned() }
    }).join(", ")
}

const TRIANGLES: u32 = 4;
const ARRAY: u32 = 0x8892;
const ELEMENTS: u32 = 0x8893;
const TEX: u32 = 0x0DE1;
const FRAMEBUFFER: u32 = 0x8D40;

pub struct Program {
    id: u32,
    uniforms: std::cell::RefCell<std::collections::HashMap<String, c_int>>,
}
impl Program {
    pub fn new(name: &str, vertex: &str, fragment: &str) -> Program {
        let id = create_program();
        for (kind, src) in [(0x8B31, vertex), (0x8B30, fragment)] {
            let s = create_shader(kind);
            let text = CString::new(format!("#version 330 core\n{src}")).unwrap();
            shader_source(s, 1, &text.as_ptr(), std::ptr::null());
            compile_shader(s);
            let mut ok = 0;
            get_shader(s, 0x8B81, &mut ok);
            if ok == 0 {
                let mut log = vec![0u8; 4000];
                let mut n = 0;
                get_shader_log(s, 4000, &mut n, log.as_mut_ptr().cast());
                panic!("shader {name}: {}", String::from_utf8_lossy(&log[..n as usize]));
            }
            attach_shader(id, s);
        }
        link_program(id);
        let mut ok = 0;
        get_program(id, 0x8B82, &mut ok);
        if ok == 0 {
            let mut log = vec![0u8; 4000];
            let mut n = 0;
            get_program_log(id, 4000, &mut n, log.as_mut_ptr().cast());
            panic!("program {name}: {}", String::from_utf8_lossy(&log[..n as usize]));
        }
        Program { id, uniforms: Default::default() }
    }
    pub fn bind(&self) {
        use_program(self.id);
    }
    fn at(&self, name: &str) -> c_int {
        let mut cache = self.uniforms.borrow_mut();
        if let Some(&loc) = cache.get(name) { return loc; }
        let key = CString::new(name).unwrap();
        let loc = uniform_location(self.id, key.as_ptr());
        cache.insert(name.to_string(), loc);
        loc
    }
    pub fn int(&self, n: &str, v: i32) {
        uniform_1i(self.at(n), v);
    }
    /// One to four numbers.
    pub fn floats(&self, n: &str, v: &[f32]) {
        let l = self.at(n);
        match *v {
            [a] => uniform_1f(l, a),
            [a, b] => uniform_2f(l, a, b),
            [a, b, c] => uniform_3f(l, a, b, c),
            [a, b, c, d] => uniform_4f(l, a, b, c, d),
            _ => unreachable!(),
        }
    }
    pub fn fours(&self, n: &str, v: &[[f32; 4]]) {
        uniform_4fv(self.at(n), v.len() as c_int, v.as_ptr().cast());
    }
    pub fn mats(&self, n: &str, m: &[crate::math::Mat4]) {
        uniform_matrix(self.at(n), m.len() as c_int, 0, m.as_ptr().cast());
    }
}

fn layout(stride: usize, attrs: &[Attr], div: u32) {
    let mut off = 0usize;
    for a in attrs {
        let (i, size) = match *a {
            Attr::F32(i, n) => {
                attrib(i, n, 0x1406, 0, stride as c_int, off as *const c_void);
                (i, n as usize * 4)
            }
            Attr::I8n(i, n) => {
                attrib(i, n, 0x1400, 1, stride as c_int, off as *const c_void);
                (i, n as usize)
            }
            Attr::U8n(i, n) => {
                attrib(i, n, 0x1401, 1, stride as c_int, off as *const c_void);
                (i, n as usize)
            }
            Attr::U8(i, n) => {
                attrib_int(i, n, 0x1401, stride as c_int, off as *const c_void);
                (i, n as usize)
            }
            Attr::I16n(i, n) => {
                attrib(i, n, 0x1402, 1, stride as c_int, off as *const c_void);
                (i, n as usize * 2)
            }
        };
        enable_attrib(i);
        divisor(i, div);
        off += size;
    }
    assert_eq!(off, stride, "the attributes do not match the vertex");
}

/// Vertices and indices on the graphics card, with optional instances.
pub struct Mesh {
    vao: u32,
    vbo: u32,
    ibo: u32,
    inst: u32,
}
fn upload<T: Copy>(target: u32, buf: u32, d: &[T], usage: u32) {
    bind_buffer(target, buf);
    buffer_data(target, std::mem::size_of_val(d) as isize, d.as_ptr().cast(), usage);
}
impl Mesh {
    pub fn new<V: Copy>(verts: &[V], idx: &[u32], attrs: &[Attr]) -> Mesh {
        let mut m = Mesh { vao: 0, vbo: 0, ibo: 0, inst: 0 };
        gen_vertex_arrays(1, &mut m.vao);
        gen_buffers(1, &mut m.vbo);
        gen_buffers(1, &mut m.ibo);
        bind_vertex_array(m.vao);
        upload(ARRAY, m.vbo, verts, 0x88E4);
        upload(ELEMENTS, m.ibo, idx, 0x88E4);
        layout(std::mem::size_of::<V>(), attrs, 0);
        m
    }
    /// Adds a second buffer that steps once per instance.
    pub fn instanced<I: Copy>(&mut self, attrs: &[Attr]) {
        gen_buffers(1, &mut self.inst);
        bind_vertex_array(self.vao);
        bind_buffer(ARRAY, self.inst);
        layout(std::mem::size_of::<I>(), attrs, 1);
    }
    /// Replaces the vertices, for things that change shape every frame.
    pub fn refill<V: Copy>(&mut self, verts: &[V], idx: Option<&[u32]>) {
        bind_vertex_array(self.vao);
        upload(ARRAY, self.vbo, verts, 0x88E8);
        if let Some(i) = idx {
            upload(ELEMENTS, self.ibo, i, 0x88E8);
        }
    }
    pub fn draw(&self, first: u32, n: u32) {
        bind_vertex_array(self.vao);
        draw_elements(TRIANGLES, n as c_int, 0x1405, (first as usize * 4) as *const c_void);
    }
    pub fn fill_instances<I: Copy>(&self, inst: &[I]) {
        upload(ARRAY, self.inst, inst, 0x88E8);
    }
    pub fn draw_many(&self, count: u32, n: u32) {
        bind_vertex_array(self.vao);
        draw_elements_instanced(TRIANGLES, count as c_int, 0x1405, std::ptr::null(), n as c_int);
    }
}
impl Drop for Mesh {
    fn drop(&mut self) {
        delete_vertex_arrays(1, &self.vao);
        for b in [self.vbo, self.ibo, self.inst] {
            if b != 0 {
                delete_buffers(1, &b);
            }
        }
    }
}

pub struct Texture {
    id: u32,
    kind: Kind,
}
impl Texture {
    pub fn new(w: u32, h: u32, kind: Kind, data: Option<&[u8]>, smooth: bool, mips: bool) -> Texture {
        let mut id = 0;
        gen_textures(1, &mut id);
        bind_texture_raw(TEX, id);
        let (internal, format, ty) = Self::format(kind);
        pixel_store(0x0CF5, 1);
        tex_image(TEX, 0, internal, w as c_int, h as c_int, 0, format, ty, data.map_or(std::ptr::null(), |d| d.as_ptr().cast()));
        let mag = if smooth { 0x2601 } else { 0x2600 };
        tex_param(TEX, 0x2800, mag);
        tex_param(TEX, 0x2801, if mips { 0x2703 } else { mag });
        tex_param(TEX, 0x2802, 0x812F);
        tex_param(TEX, 0x2803, 0x812F);
        if mips {
            generate_mipmap(TEX);
        }
        Texture { id, kind }
    }
    fn format(k: Kind) -> (c_int, u32, u32) {
        match k {
            Kind::Rgba8 => (0x8058, 0x1908, 0x1401),
            Kind::R8 => (0x8229, 0x1903, 0x1401),
            Kind::Rgba16f => (0x881A, 0x1908, 0x140B),
            Kind::Depth => (0x81A6, 0x1902, 0x1405),
        }
    }
    /// Lets the card compare depths itself, which gives soft shadow edges for free.
    pub fn compare(&self) {
        bind_texture_raw(TEX, self.id);
        tex_param(TEX, 0x884C, 0x884E);
    }
    pub fn patch(&self, x: u32, y: u32, w: u32, h: u32, data: &[u8]) {
        let (_, format, ty) = Self::format(self.kind);
        bind_texture_raw(TEX, self.id);
        pixel_store(0x0CF5, 1);
        tex_sub(TEX, 0, x as c_int, y as c_int, w as c_int, h as c_int, format, ty, data.as_ptr().cast());
    }
    pub fn bind(&self, unit: u32) {
        active_texture(0x84C0 + unit);
        bind_texture_raw(TEX, self.id);
    }
}
impl Drop for Texture {
    fn drop(&mut self) {
        delete_textures(1, &self.id);
    }
}

/// What one draws into, when it is not the window.
pub struct Target(u32);
impl Target {
    pub fn new(colour: &[&Texture], depth: Option<&Texture>) -> Target {
        let mut fbo = 0;
        gen_framebuffers(1, &mut fbo);
        bind_framebuffer(FRAMEBUFFER, fbo);
        for (i, t) in colour.iter().enumerate() {
            framebuffer_texture(FRAMEBUFFER, 0x8CE0 + i as u32, TEX, t.id, 0);
        }
        if let Some(d) = depth {
            framebuffer_texture(FRAMEBUFFER, 0x8D00, TEX, d.id, 0);
        }
        let list: Vec<u32> = (0..colour.len() as u32).map(|i| 0x8CE0 + i).collect();
        draw_buffers(list.len() as c_int, list.as_ptr());
        assert_eq!(check_framebuffer(FRAMEBUFFER), 0x8CD5, "framebuffer");
        Target(fbo)
    }
    pub fn bind(&self, w: u32, h: u32) {
        bind_framebuffer(FRAMEBUFFER, self.0);
        viewport(0, 0, w as c_int, h as c_int);
    }
}
impl Drop for Target {
    fn drop(&mut self) {
        delete_framebuffers(1, &self.0);
    }
}
pub fn screen(w: u32, h: u32) {
    bind_framebuffer(FRAMEBUFFER, 0);
    viewport(0, 0, w as c_int, h as c_int);
}
/// Only a part of the window, counted from its left edge.
pub fn screen_part(x: u32, w: u32, h: u32) {
    bind_framebuffer(FRAMEBUFFER, 0);
    viewport(x as c_int, 0, w as c_int, h as c_int);
}
/// Reads the window as rows of RGB from the top down.
pub fn capture(w: u32, h: u32) -> Vec<u8> {
    let row = w as usize * 3;
    let mut raw = vec![0u8; row * h as usize];
    pixel_store(0x0D05, 1);
    read_pixels(0, 0, w as c_int, h as c_int, 0x1907, 0x1401, raw.as_mut_ptr().cast());
    raw.chunks(row).rev().flatten().copied().collect()
}

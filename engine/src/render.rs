//! Draws a scene: shadows, light in two tones, ink lines, sky and water.

use crate::gl::{self, Attr, Kind, Mesh, Program, Target, Texture};
use crate::math::*;
use crate::mesh::{Inst, INSTANCE};

const COMMON: &str = include_str!("shaders/common.glsl");
const SHADOW: u32 = 3072;
const NEAR: f32 = 0.12;
const FAR: f32 = 1400.0;

/// The light and the weather.
#[derive(Clone)]
pub struct Env {
    pub sun: Vec3,
    pub sun_col: Vec3,
    pub top: Vec3,
    pub low: Vec3,
    pub shade: Vec3,
    pub night: f32,
    pub fog: f32,
    pub time: f32,
    pub wind: [f32; 2],
    pub wet: f32,
    pub hurt: f32,
    pub lamps: Vec<[f32; 4]>,
    /// Where grass bends away: a point and how far around it.
    pub push: [f32; 4],
    pub ink: f32,
}
pub struct Camera {
    pub eye: Vec3,
    pub to: Vec3,
    pub fov: f32,
}
pub struct Fixed<'a> {
    pub mesh: &'a Mesh,
    pub model: Mat4,
    pub centre: Vec3,
    pub radius: f32,
    pub shadow: bool,
    pub two_sided: bool,
    pub flash: [f32; 4],
}
pub struct Figure<'a> {
    pub mesh: &'a Mesh,
    pub bones: Vec<Mat4>,
    pub face: Option<&'a Texture>,
    /// Which part of the face picture to show: scale and offset.
    pub mood: [f32; 4],
    pub flash: [f32; 4],
    pub centre: Vec3,
}
pub struct Crowd<'a> {
    pub mesh: &'a Mesh,
    pub count: usize,
    pub shadow: bool,
}
#[derive(Default)]
pub struct Scene<'a> {
    pub fixed: Vec<Fixed<'a>>,
    pub figures: Vec<Figure<'a>>,
    pub crowds: Vec<Crowd<'a>>,
    pub water: Vec<&'a Mesh>,
    pub sprites: Vec<Inst>,
    /// Things one can see through: the fourth number of each normal says how much there is of them.
    pub glass: Vec<Fixed<'a>>,
    /// Middle of the shadows, usually the hero.
    pub focus: Vec3,
}

pub struct Renderer {
    fixed: Program,
    figure: Program,
    crowd: Program,
    dark: [Program; 3],
    sky: Program,
    water: Program,
    sprite: Program,
    post: Program,
    smooth: Program,
    shadow: Target,
    scene: Target,
    mid: Target,
    quad: Mesh,
    empty: Mesh,
    size: (u32, u32),
    pub scale: f32,
    pub view: Mat4,
    /// Triangles in the last picture, shadows included.
    pub count: std::cell::Cell<usize>,
}
/// The six planes that bound what the camera sees.
fn planes(m: &Mat4) -> [[f32; 4]; 6] {
    let r = |i: usize| [m.0[i], m.0[i + 4], m.0[i + 8], m.0[i + 12]];
    let w = r(3);
    std::array::from_fn(|k| {
        let a = r(k / 2);
        let s = if k % 2 == 0 { 1.0 } else { -1.0 };
        let p: [f32; 4] = std::array::from_fn(|i| w[i] + a[i] * s);
        let l = v3(p[0], p[1], p[2]).len();
        p.map(|v| v / l)
    })
}
fn seen(pl: &[[f32; 4]; 6], c: Vec3, r: f32) -> bool {
    pl.iter().all(|p| p[0] * c.x + p[1] * c.y + p[2] * c.z + p[3] > -r)
}
impl Renderer {
    pub fn new(w: u32, h: u32) -> Renderer {
        let vs = include_str!("shaders/scene.vert");
        let fs = format!("{COMMON}{}", include_str!("shaders/scene.frag"));
        let full = include_str!("shaders/full.vert");
        let kinds = ["", "#define SKIN\n", "#define INST\n"];
        let [fixed, figure, crowd] = kinds.map(|d| Program::new("scene", &format!("{d}{vs}"), &fs));
        let dark = kinds.map(|d| Program::new("shadow", &format!("{d}{vs}"), include_str!("shaders/shadow.frag")));
        let quad = [v3(-1., -1., 0.), v3(1., -1., 0.), v3(1., 1., 0.), v3(-1., 1., 0.)];
        let (scene, mid) = Self::targets(w, h);
        Renderer {
            fixed,
            figure,
            crowd,
            dark,
            sky: Program::new("sky", full, &format!("{COMMON}{}", include_str!("shaders/sky.frag"))),
            water: Program::new("water", vs, &format!("{COMMON}{}", include_str!("shaders/water.frag"))),
            sprite: Program::new("sprite", include_str!("shaders/sprite.vert"), include_str!("shaders/sprite.frag")),
            post: Program::new("post", full, &format!("{COMMON}{}", include_str!("shaders/post.frag"))),
            smooth: Program::new("smooth", full, include_str!("shaders/smooth.frag")),
            shadow: Target::new(vec![], Some(Texture::new(SHADOW, SHADOW, Kind::Depth, None, true, false).compare())),
            scene,
            mid,
            quad: Mesh::new(&quad, &[0, 1, 2, 0, 2, 3], &[Attr::F32(0, 3)]).instanced::<Inst>(&INSTANCE),
            empty: Mesh::new(&quad, &[0, 1, 2], &[Attr::F32(0, 3)]),
            size: (w, h),
            scale: 1.0,
            view: Mat4::ID,
            count: Default::default(),
        }
    }
    fn targets(w: u32, h: u32) -> (Target, Target) {
        let t = |k, s| Texture::new(w.max(1), h.max(1), k, None, s, false);
        (Target::new(vec![t(Kind::Rgba16f, true), t(Kind::Rgba8, false)], Some(t(Kind::Depth, false))), Target::new(vec![t(Kind::Rgba8, true)], None))
    }
    pub fn resize(&mut self, w: u32, h: u32, scale: f32) {
        if (w, h) != self.size || scale != self.scale {
            self.size = (w, h);
            self.scale = scale;
            (self.scene, self.mid) = Self::targets((w as f32 * scale) as u32, (h as f32 * scale) as u32);
        }
    }
    fn light(p: &Program, e: &Env, eye: Vec3) {
        p.bind().float("uTime", e.time).float("uNight", e.night).vec3("uSun", e.sun).vec3("uSunCol", e.sun_col);
        p.vec3("uSkyTop", e.top).vec3("uSkyLow", e.low).vec3("uShade", e.shade).vec3("uEye", eye).float("uFog", e.fog);
    }
    /// Everything that casts a shadow or has a colour, drawn with one of two sets of programs.
    fn solid(&self, s: &Scene, prog: [&Program; 3], view: &Mat4, e: &Env, shadow: bool) {
        let pl = planes(view);
        let sided = |two: bool| if two { gl::disable(gl::CULL) } else { gl::enable(gl::CULL) };
        let [fixed, figure, crowd] = prog;
        fixed.bind().mat("uView", view);
        for f in s.fixed.iter().filter(|f| (!shadow || f.shadow) && seen(&pl, f.centre, f.radius)) {
            sided(f.two_sided || shadow);
            fixed.mat("uModel", &f.model);
            if !shadow {
                fixed.vec4("uFlash", f.flash);
            }
            self.count.set(self.count.get() + f.mesh.count / 3);
            f.mesh.draw();
        }
        crowd.bind().mat("uView", view).vec2("uWind", e.wind[0], e.wind[1]).float("uClock", e.time).vec4("uPush", e.push);
        if !shadow {
            crowd.vec4("uFlash", [0.0; 4]);
        }
        gl::disable(gl::CULL);
        for c in s.crowds.iter().filter(|c| !shadow || c.shadow) {
            self.count.set(self.count.get() + c.mesh.count / 3 * c.count);
            c.mesh.draw_many(c.count);
        }
        figure.bind().mat("uView", view);
        for f in s.figures.iter().filter(|f| seen(&pl, f.centre, 3.0) && (!shadow || (f.centre - s.focus).flat() < 30.0)) {
            figure.mats("uBones", &f.bones);
            if !shadow {
                figure.vec4("uFlash", f.flash).vec4("uMood", f.mood);
                if let Some(t) = f.face {
                    t.bind(1);
                }
            }
            self.count.set(self.count.get() + f.mesh.count / 3);
            f.mesh.draw();
        }
        gl::enable(gl::CULL);
    }
    pub fn frame(&mut self, cam: &Camera, e: &Env, s: &Scene) {
        self.count.set(0);
        let (w, h) = (self.scene.w, self.scene.h);
        let view = Mat4::perspective(cam.fov, w as f32 / h as f32, NEAR, FAR) * Mat4::look(cam.eye, cam.to);
        self.view = view;
        // shadows follow in whole steps so that their edges do not crawl
        let r = 58.0;
        let mut turn = Mat4::look(e.sun, Vec3::ZERO);
        (turn.0[12], turn.0[13], turn.0[14]) = (0.0, 0.0, 0.0);
        let mut c = turn.dir(s.focus);
        let step = 2.0 * r / SHADOW as f32;
        c = v3((c.x / step).floor() * step, (c.y / step).floor() * step, c.z);
        let sv = Mat4::ortho(r, r, -160.0, 160.0) * Mat4::at(-c) * turn;
        gl::enable(gl::DEPTH_TEST);
        gl::depth_func(0x0203);
        gl::depth_mask(1);
        gl::disable(gl::BLEND);
        self.shadow.bind();
        gl::clear(0x100);
        gl::enable(gl::OFFSET);
        gl::polygon_offset(1.6, 2.5);
        self.solid(s, [&self.dark[0], &self.dark[1], &self.dark[2]], &sv, e, true);
        gl::disable(gl::OFFSET);

        self.scene.bind();
        gl::clear_color(0.0, 0.0, 0.0, 0.0);
        gl::clear(0x4100);
        self.shadow.depth.as_ref().unwrap().bind(0);
        for p in [&self.fixed, &self.figure, &self.crowd] {
            Self::light(p, e, cam.eye);
            p.int("uShadow", 0).int("uFace", 1).mat("uShadowMat", &sv).float("uWet", e.wet);
            let mut l = [[0f32; 4]; 8];
            l.iter_mut().zip(&e.lamps).for_each(|(a, b)| *a = *b);
            p.vec4s("uLamp", &l);
        }
        self.solid(s, [&self.fixed, &self.figure, &self.crowd], &view, e, false);

        gl::disable(gl::CULL);
        gl::depth_mask(0);
        Self::light(&self.sky, e, cam.eye);
        self.sky.mat("uInv", &view.inverse());
        self.full();
        gl::enable(gl::BLEND);
        // the opacity left behind tells how much ink still shows through
        gl::blend_separate(0x0302, 0x0303, 0, 0x0303);
        gl::color_mask_i(1, 0, 0, 0, 0);
        if !s.water.is_empty() {
            Self::light(&self.water, e, cam.eye);
            self.water.mat("uView", &view).mat("uModel", &Mat4::ID);
            s.water.iter().for_each(|m| m.draw());
        }
        if !s.glass.is_empty() {
            self.fixed.bind().float("uGlass", 0.85).vec4("uFlash", [0.0; 4]);
            for g in &s.glass {
                self.fixed.mat("uModel", &g.model);
                g.mesh.draw();
            }
            self.fixed.float("uGlass", 0.0);
        }
        if !s.sprites.is_empty() {
            let f = (cam.to - cam.eye).norm();
            let right = f.cross(Vec3::Y).norm();
            self.sprite.bind().mat("uView", &view).vec3("uRight", right).vec3("uUp", right.cross(f));
            self.quad.fill_instances(&s.sprites);
            self.quad.draw_many(s.sprites.len());
        }
        gl::color_mask_i(1, 1, 1, 1, 1);
        gl::disable(gl::BLEND);
        gl::disable(gl::DEPTH_TEST);

        self.mid.bind();
        self.scene.colour[0].bind(0);
        self.scene.colour[1].bind(1);
        self.scene.depth.as_ref().unwrap().bind(2);
        self.post.bind().int("uCol", 0).int("uNorm", 1).int("uDepth", 2).vec2("uPx", 1.0 / w as f32, 1.0 / h as f32);
        self.post.float("uNear", NEAR).float("uFar", FAR).float("uInk", e.ink * (h as f32 / 1000.0).max(0.8)).float("uHurt", e.hurt);
        self.full();
        gl::screen(self.size.0, self.size.1);
        self.mid.colour[0].bind(0);
        self.smooth.bind().int("uCol", 0).vec2("uPx", 1.0 / w as f32, 1.0 / h as f32);
        self.full();
    }
    fn full(&self) {
        self.empty.draw();
    }
}

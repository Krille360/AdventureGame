//! A stone has two radial end cuts on a bend. Keep its actual footprint
//! for both junction trimming and the walkable surface.
use super::map::*;
use ink::*;

#[derive(Clone, Copy)]
pub(super) struct Kerb {
    pub corners: [Vec3; 4],
    pub top: f32,
}

impl Kerb {
    fn edges(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.corners.iter().enumerate().map(|(i, &a)| {
            let d = self.corners[(i + 1) % 4] - a;
            (a, v3(d.z, 0., -d.x))
        })
    }

    pub fn supports(&self, x: f32, z: f32) -> bool {
        // Bridge mortar joints and support the toe of a boot at the lip.
        self.edges()
            .all(|(a, n)| (v3(x, 0., z) - a).dot(n) >= -0.045 * n.len())
    }

    fn overlaps(&self, other: &Self) -> bool {
        let separated = |a: &Self, b: &Self| {
            a.edges()
                .any(|(p, n)| b.corners.iter().all(|q| (*q - p).dot(n) <= 0.))
        };
        !separated(self, other) && !separated(other, self)
    }
}

impl Solids {
    pub(super) fn fit_kerb(
        &mut self,
        seat: Option<&Seat>,
        p: Vec3,
        yaw: f32,
        length: f32,
        radius: f32,
    ) -> Option<Kerb> {
        let normal = Vec3::heading(yaw);
        let tangent = v3(normal.z, 0., -normal.x);
        let half = if radius > 0. {
            length / (2. * radius)
        } else {
            0.
        };
        let centre = p - normal * (radius * (1. - half.cos()));
        let cut = |t: f32, z: f32| {
            centre
                + normal * z
                + tangent
                    * (t * if radius > 0. {
                        radius * half.sin() + z * half.tan()
                    } else {
                        length * 0.5
                    })
        };
        let stone = |a, b| Kerb {
            corners: [cut(a, -0.135), cut(a, 0.135), cut(b, 0.135), cut(b, -0.135)],
            top: 0.,
        };
        let cell = |x: f32| (x / 12.).floor() as i32;
        let nearby = self.kerbs.get(&(cell(p.x), cell(p.z)));
        let overlaps = |k: &Kerb| nearby.is_some_and(|list| list.iter().any(|s| k.overlaps(s)));
        let clear = |t| {
            let q = cut(t, 0.);
            let d = seat.map_or_else(
                || street(q.x, q.z),
                |s| seat_street(s, q.x as f64, q.z as f64) as f32,
            );
            (-0.055..0.16).contains(&d) && !self.blocked(q.x, q.z, 0.18)
        };
        // Most pieces are whole. At crossings keep only the longest
        // unobstructed run, down to cuts of about eight millimetres.
        let mut range = (-0.985, 0.985);
        if !clear(range.0) || !clear(0.) || !clear(range.1) || overlaps(&stone(range.0, range.1)) {
            let mut start = -0.985;
            range = (start, start);
            for i in 1..=128 {
                let t = -0.985 + 1.97 * i as f32 / 128.;
                if !clear(start) || !clear(t) || overlaps(&stone(start, t)) {
                    start = t;
                } else if t - start > range.1 - range.0 {
                    range = (start, t);
                }
            }
            if (range.1 - range.0) * length < 0.12 {
                return None;
            }
        }
        let mut k = stone(range.0, range.1);
        k.top = soil(p.x, p.z) + 0.13;
        // A later candidate can reach across the grid boundary too.
        for i in cell(p.x - 1.5)..=cell(p.x + 1.5) {
            for j in cell(p.z - 1.5)..=cell(p.z + 1.5) {
                self.kerbs.entry((i, j)).or_default().push(k);
            }
        }
        Some(k)
    }
}

#[test]
fn continuous_tops_and_trimmed_crossing() {
    let mut s = Solids::default();
    for x in [11.5, 12.5] {
        let p = v3(x, 0., 60.78);
        let k = s.fit_kerb(None, p, 0., 1., 0.).unwrap();
        assert_eq!(s.height(x, p.z), k.top);
        assert!(s.fit_kerb(None, p, 0., 1., 0.).is_none());
    }
    assert!(s.height(12., 60.78) > soil(12., 60.78) + 0.12);
    assert_eq!(s.height(12., 61.1), soil(12., 61.1));
    let a = s.fit_kerb(None, v3(54.5, 0., 60.78), 0., 1., 0.).unwrap();
    let end = s
        .fit_kerb(None, v3(54.22, 0., 60.5), PI * 0.5, 1., 0.)
        .unwrap();
    assert!(!end.overlaps(&a));
    let join = end
        .corners
        .iter()
        .map(|p| p.z)
        .fold(f32::INFINITY, f32::min);
    assert!((60.915..60.925).contains(&join));
    let b = s
        .fit_kerb(None, v3(54.22, 0., 61.5), PI * 0.5, 1., 0.)
        .unwrap();
    assert!(!a.overlaps(&b) && !end.overlaps(&b));
    assert!(a.corners.iter().all(|p| p.x < 54.36));
}

#[test]
fn round_plaza_has_radial_joints_and_open_approaches() {
    let mut solids = Solids::default();
    let radius = PLAZA[2] + 0.08;
    let count = (TAU * radius).ceil();
    let origin = v3(PLAZA[0], 0., PLAZA[1]);
    let at = |angle| origin + Vec3::heading(angle) * radius;
    let mut stones = Vec::new();
    for i in 0..count as usize {
        let angle = TAU * i as f32 / count;
        let stone = solids.fit_kerb(None, at(angle), angle, TAU * radius / count, radius);
        if i == 0 {
            assert!(stone.is_none());
        }
        if let Some(k) = stone {
            assert!(stones.iter().all(|other| !k.overlaps(other)));
            stones.push(k);
        }
    }
    assert!(stones.len() > 70);
    let joint = at(TAU * 15.5 / count);
    assert!(solids.height(joint.x, joint.z) > soil(joint.x, joint.z) + 0.12);
}

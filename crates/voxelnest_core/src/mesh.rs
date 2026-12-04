//! Meshing chunk: culling wajah, AO + smooth lighting ke vertex color (r=langit, g=blok, b=AO*shade, a=frame anim/8).
use crate::content::*;
use crate::light::LightVol;
use crate::world::*;

#[derive(Default, Clone)]
pub struct MeshBuf { pub pos: Vec<[f32; 3]>, pub nor: Vec<[f32; 3]>, pub uv: Vec<[f32; 2]>, pub col: Vec<[f32; 4]>, pub idx: Vec<u32> }
#[derive(Default, Clone)]
pub struct ChunkMesh { pub opaque: MeshBuf, pub blend: MeshBuf }
impl MeshBuf { pub fn is_empty(&self) -> bool { self.idx.is_empty() } }

const FACES: [([i32; 3], [[f32; 3]; 4]); 6] = [
    ([1, 0, 0], [[1., 0., 1.], [1., 0., 0.], [1., 1., 0.], [1., 1., 1.]]),
    ([-1, 0, 0], [[0., 0., 0.], [0., 0., 1.], [0., 1., 1.], [0., 1., 0.]]),
    ([0, 1, 0], [[0., 1., 1.], [1., 1., 1.], [1., 1., 0.], [0., 1., 0.]]),
    ([0, -1, 0], [[0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.]]),
    ([0, 0, 1], [[0., 0., 1.], [1., 0., 1.], [1., 1., 1.], [0., 1., 1.]]),
    ([0, 0, -1], [[1., 0., 0.], [0., 0., 0.], [0., 1., 0.], [1., 1., 0.]]),
];
const SHADE: [f32; 6] = [0.82, 0.82, 1.0, 0.55, 0.70, 0.70];
const AOF: [f32; 4] = [0.50, 0.68, 0.84, 1.0];
pub fn face_of_facing(f: u8) -> usize { match f & 3 { 0 => 5, 1 => 0, 2 => 4, _ => 1 } }

struct Ctx<'a> { w: &'a World, c: &'a Content, l: &'a LightVol, au: f32, av: f32, ev: f32 }
impl<'a> Ctx<'a> {
    fn opq(&self, x: i32, y: i32, z: i32) -> bool { self.c.b(self.w.get(x, y, z)).opaque }
    fn lt(&self, x: i32, y: i32, z: i32) -> (f32, f32) { let (s, b) = self.l.get(x, y, z); (s as f32 / 15., b as f32 / 15.) }
    /// uv dalam tile dengan inset setengah-seperempat texel.
    fn uvr(&self, t: &Tile, u0: f32, v0: f32, u1: f32, v1: f32) -> [[f32; 2]; 4] {
        let (w, h) = (t.uv[2] - t.uv[0], t.uv[3] - t.uv[1]); let (ex, ey) = (self.au * 0.3, self.av * 0.3);
        let (a, b, c, d) = (t.uv[0] + w * u0 + ex, t.uv[0] + w * u1 - ex, t.uv[1] + h * v0 + ey, t.uv[1] + h * v1 - ey);
        [[a, d], [b, d], [b, c], [a, c]]
    }
}
fn push(buf: &mut MeshBuf, p: [[f32; 3]; 4], n: [f32; 3], uv: [[f32; 2]; 4], col: [[f32; 4]; 4], flip: bool) {
    let b = buf.pos.len() as u32;
    for i in 0..4 { buf.pos.push(p[i]); buf.nor.push(n); buf.uv.push(uv[i]); buf.col.push(col[i]); }
    if flip { buf.idx.extend_from_slice(&[b + 1, b + 2, b + 3, b + 1, b + 3, b]); } else { buf.idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]); }
}

pub fn build(world: &World, c: &Content, l: &LightVol, cx: i32, cz: i32) -> ChunkMesh {
    let ch = match world.chunks.get(&(cx, cz)) { Some(c) => c, None => return ChunkMesh::default() };
    let at = &c.atlas; let ctx = Ctx { w: world, c, l, au: 1.0 / at.size[0] as f32, av: 1.0 / at.size[1] as f32, ev: 0.0 }; let _ = ctx.ev;
    let mut out = ChunkMesh::default(); let (ox, oz) = (cx * CS, cz * CS);
    let wet = c.tile("garden_plot_wet");
    for y in 0..H { for lz in 0..CS { for lx in 0..CS {
        let id = ch.blocks[idx(lx, y, lz)]; if id == AIR { continue; }
        let d = c.b(id); let (x, z) = (ox + lx, oz + lz); let m = ch.meta[idx(lx, y, lz)]; let o = [lx as f32, y as f32, lz as f32];
        match d.render {
            Render::Cube => {
                for f in 0..6 {
                    let (n, _) = FACES[f]; let (nx, ny, nz) = (x + n[0], y + n[1], z + n[2]); let nid = world.get(nx, ny, nz);
                    if c.b(nid).opaque || (nid == id && d.json.transparent) { continue; }
                    let mut t = match f { 2 => d.tiles.top, 3 => d.tiles.bottom, _ => d.tiles.side };
                    if f >= 4 || f < 2 { if d.interact == Interact::Furnace && f == face_of_facing(m) { t = if m & M_OPEN != 0 { d.tiles.front_on } else { d.tiles.front }; } }
                    let buf = if d.json.blend { &mut out.blend } else { &mut out.opaque };
                    face(&ctx, buf, f, (x, y, z), o, [0., 0., 0., 1., 1., 1.], &t, false);
                }
            }
            Render::Box => {
                let bb = block_box(d, m);
                for f in 0..6 {
                    let (n, _) = FACES[f]; let nid = world.get(x + n[0], y + n[1], z + n[2]);
                    let on_edge = match f { 0 => bb[3] >= 1., 1 => bb[0] <= 0., 2 => bb[4] >= 1., 3 => bb[1] <= 0., 4 => bb[5] >= 1., _ => bb[2] <= 0. };
                    if on_edge && c.b(nid).opaque { continue; }
                    let mut t = match f { 2 => d.tiles.top, 3 => d.tiles.bottom, _ => d.tiles.side };
                    if f == 2 && d.interact == Interact::GardenPlot && m & M_WET != 0 { t = wet; }
                    face(&ctx, &mut out.opaque, f, (x, y, z), o, bb, &t, true);
                }
            }
            Render::Door => {
                if let Some(a) = door_box(m) { let bb = [a[0], 0., a[2], a[3], 1., a[5]]; let t = if m & M_UPPER != 0 { d.tiles.upper } else { d.tiles.side };
                    for f in 0..6 { face(&ctx, &mut out.opaque, f, (x, y, z), o, bb, &t, true); } }
            }
            Render::Cross => {
                let t = if let Some(_) = &d.json.crop { d.tiles.stages.get(stage(m) as usize).copied().unwrap_or(d.tiles.top) } else { d.tiles.top };
                let (s, b) = ctx.lt(x, y, z); let col = [s, b, 1.0, t.frames as f32 / 8.0]; let uv = ctx.uvr(&t, 0., 0., 1., 1.);
                let hang = d.json.render == "hanging"; let _ = hang;
                for (a, bb) in [([0.05, 0., 0.05], [0.95, 0., 0.95]), ([0.95, 0., 0.05], [0.05, 0., 0.95])] {
                    let p = [[o[0] + a[0], o[1], o[2] + a[2]], [o[0] + bb[0], o[1], o[2] + bb[2]], [o[0] + bb[0], o[1] + 1., o[2] + bb[2]], [o[0] + a[0], o[1] + 1., o[2] + a[2]]];
                    push(&mut out.opaque, p, [0., 1., 0.], uv, [col; 4], false);
                    push(&mut out.opaque, [p[1], p[0], p[3], p[2]], [0., 1., 0.], uv, [col; 4], false);
                }
            }
            Render::Ladder => {
                let t = d.tiles.top; let (s, b) = ctx.lt(x, y, z); let col = [s, b, 0.95, t.frames as f32 / 8.0]; let uv = ctx.uvr(&t, 0., 0., 1., 1.); let e = 0.06;
                let p = match m & 3 { 0 => [[1., 0., e], [0., 0., e], [0., 1., e], [1., 1., e]], 1 => [[1. - e, 0., 1.], [1. - e, 0., 0.], [1. - e, 1., 0.], [1. - e, 1., 1.]], 2 => [[0., 0., 1. - e], [1., 0., 1. - e], [1., 1., 1. - e], [0., 1., 1. - e]], _ => [[e, 0., 0.], [e, 0., 1.], [e, 1., 1.], [e, 1., 0.]] };
                let p = p.map(|v| [v[0] + o[0], v[1] + o[1], v[2] + o[2]]);
                push(&mut out.opaque, p, [0., 1., 0.], uv, [col; 4], false); push(&mut out.opaque, [p[1], p[0], p[3], p[2]], [0., 1., 0.], uv, [col; 4], false);
            }
            Render::Fluid => {
                let above_w = world.get(x, y + 1, z) == id; let top_h = if above_w { 1.0 } else { 0.875 };
                let (s, b) = ctx.lt(x, y + 1, z); let t = d.tiles.top; let uv = ctx.uvr(&t, 0., 0., 1., 1.);
                if !above_w && !c.b(world.get(x, y + 1, z)).opaque { let col = [s, b, 0.95, 0.0]; push(&mut out.blend, [[o[0], o[1] + top_h, o[2] + 1.], [o[0] + 1., o[1] + top_h, o[2] + 1.], [o[0] + 1., o[1] + top_h, o[2]], [o[0], o[1] + top_h, o[2]]], [0., 1., 0.], uv, [col; 4], false); }
                for f in [0usize, 1, 4, 5] { let (n, cs) = FACES[f]; let nid = world.get(x + n[0], y, z + n[2]); if nid == id || c.b(nid).opaque { continue; }
                    let (s, b) = ctx.lt(x + n[0], y, z + n[2]); let col = [s, b, SHADE[f], 0.0];
                    let p = cs.map(|v| [o[0] + v[0], o[1] + v[1] * top_h, o[2] + v[2]]); push(&mut out.blend, p, [n[0] as f32, 0., n[2] as f32], uv, [col; 4], false); }
                if !c.b(world.get(x, y - 1, z)).opaque && world.get(x, y - 1, z) != id && y > 0 { let (s, b) = ctx.lt(x, y - 1, z); let col = [s, b, SHADE[3], 0.0];
                    push(&mut out.blend, FACES[3].1.map(|v| [o[0] + v[0], o[1], o[2] + v[2]]), [0., -1., 0.], uv, [col; 4], false); }
            }
        }
    } } }
    out
}

/// Satu wajah kubus/boks dengan AO + smooth lighting.
fn face(ctx: &Ctx, buf: &mut MeshBuf, f: usize, cell: (i32, i32, i32), o: [f32; 3], bb: [f32; 6], t: &Tile, boxy: bool) {
    let (n, corners) = FACES[f]; let axis = n.iter().position(|&v| v != 0).unwrap();
    let (x, y, z) = cell; let mut p = [[0f32; 3]; 4]; let mut col = [[0f32; 4]; 4]; let mut ao_v = [0f32; 4];
    let fr = t.frames as f32 / 8.0;
    for (i, cn) in corners.iter().enumerate() {
        p[i] = [o[0] + bb[0] + cn[0] * (bb[3] - bb[0]), o[1] + bb[1] + cn[1] * (bb[4] - bb[1]), o[2] + bb[2] + cn[2] * (bb[5] - bb[2])];
        // sampel tetangga untuk AO/cahaya
        let mut d = [0i32; 3]; for a in 0..3 { if a != axis { d[a] = if cn[a] > 0.5 { 1 } else { -1 }; } }
        let base = [x + n[0], y + n[1], z + n[2]];
        let ax: Vec<usize> = (0..3).filter(|&a| a != axis).collect();
        let s1 = { let mut q = base; q[ax[0]] += d[ax[0]]; q }; let s2 = { let mut q = base; q[ax[1]] += d[ax[1]]; q };
        let cr = { let mut q = base; q[ax[0]] += d[ax[0]]; q[ax[1]] += d[ax[1]]; q };
        let (o1, o2, oc) = (ctx.opq(s1[0], s1[1], s1[2]), ctx.opq(s2[0], s2[1], s2[2]), ctx.opq(cr[0], cr[1], cr[2]));
        let ao = if o1 && o2 { 0 } else { 3 - (o1 as usize + o2 as usize + oc as usize) }; ao_v[i] = AOF[ao];
        let (mut ss, mut bs, mut cnt) = (0., 0., 0.);
        for q in [base, s1, s2, cr] { if !ctx.opq(q[0], q[1], q[2]) || q == base { let (a, b) = ctx.lt(q[0], q[1], q[2]); ss += a; bs += b; cnt += 1.; } }
        let cnt = if cnt == 0. { 1. } else { cnt }; col[i] = [ss / cnt, bs / cnt, ao_v[i] * SHADE[f], fr];
    }
    // UV: sisi horizontal memakai rentang sumbu mendatar, vertikal dari y
    let (u0, u1, v0, v1) = if boxy {
        match f { 0 | 1 => (bb[2], bb[5], 1. - bb[4], 1. - bb[1]), 4 | 5 => (bb[0], bb[3], 1. - bb[4], 1. - bb[1]), _ => (bb[0], bb[3], 1. - bb[5], 1. - bb[2]) }
    } else { (0., 1., 0., 1.) };
    let mut uv = ctx.uvr(t, u0, v0, u1, v1);
    if boxy && (f == 5 || f == 1) { uv = ctx.uvr(t, 1. - u1, v0, 1. - u0, v1); }
    let flip = ao_v[0] + ao_v[2] < ao_v[1] + ao_v[3];
    push(buf, p, [n[0] as f32, n[1] as f32, n[2] as f32], uv, col, flip);
}

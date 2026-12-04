//! Noise deterministik (value noise + fbm) tanpa dependensi.
#[inline] pub fn hash3(seed: u32, x: i32, y: i32, z: i32) -> u32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1) ^ (x as u32).wrapping_mul(0x85EB_CA6B) ^ (y as u32).wrapping_mul(0xC2B2_AE35) ^ (z as u32).wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15; h = h.wrapping_mul(0x2C1B_3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A_2D39); h ^ (h >> 15)
}
#[inline] pub fn hash2(seed: u32, x: i32, z: i32) -> u32 { hash3(seed, x, 0x1234, z) }
#[inline] pub fn rnd01(h: u32) -> f32 { (h >> 8) as f32 / 16_777_216.0 }
#[inline] fn fade(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
#[inline] fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn value2(seed: u32, x: f32, z: f32) -> f32 {
    let (xi, zi) = (x.floor(), z.floor()); let (fx, fz) = (fade(x - xi), fade(z - zi)); let (xi, zi) = (xi as i32, zi as i32);
    let v = |dx, dz| rnd01(hash2(seed, xi + dx, zi + dz));
    lerp(lerp(v(0, 0), v(1, 0), fx), lerp(v(0, 1), v(1, 1), fx), fz)
}
pub fn value3(seed: u32, x: f32, y: f32, z: f32) -> f32 {
    let (xf, yf, zf) = (x.floor(), y.floor(), z.floor()); let (fx, fy, fz) = (fade(x - xf), fade(y - yf), fade(z - zf)); let (xi, yi, zi) = (xf as i32, yf as i32, zf as i32);
    let v = |dx, dy, dz| rnd01(hash3(seed, xi + dx, yi + dy, zi + dz));
    let a = lerp(lerp(v(0, 0, 0), v(1, 0, 0), fx), lerp(v(0, 1, 0), v(1, 1, 0), fx), fy);
    let b = lerp(lerp(v(0, 0, 1), v(1, 0, 1), fx), lerp(v(0, 1, 1), v(1, 1, 1), fx), fy);
    lerp(a, b, fz)
}
pub fn fbm2(seed: u32, x: f32, z: f32, oct: u32) -> f32 {
    let (mut a, mut f, mut s, mut n) = (0.5, 1.0, 0.0, 0.0);
    for i in 0..oct { s += a * value2(seed.wrapping_add(i * 101), x * f, z * f); n += a; a *= 0.5; f *= 2.0; }
    s / n
}
/// RNG kecil (xorshift) untuk simulasi; deterministik per seed.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Rng(seed ^ 0x9E37_79B9_7F4A_7C15 | 1) }
    pub fn next_u32(&mut self) -> u32 { let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; (x >> 32) as u32 }
    pub fn f(&mut self) -> f32 { (self.next_u32() >> 8) as f32 / 16_777_216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn int(&mut self, a: i32, b: i32) -> i32 { if b <= a { a } else { a + (self.next_u32() % (b - a + 1) as u32) as i32 } }
    pub fn chance(&mut self, p: f32) -> bool { self.f() < p }
}

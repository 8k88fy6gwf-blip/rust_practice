//! ALG-12: Curve25519 Field Arithmetic & X25519 Montgomery Ladder — Reference Solution.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fe(pub [i64; 16]);

const A24: Fe = Fe([0xDB41, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]); // 121665

fn car25519(o: &mut [i64; 16]) {
    for i in 0..16 {
        o[i] += 1 << 16;
        let c = o[i] >> 16;
        if i < 15 {
            o[i + 1] += c - 1;
        } else {
            o[0] += 38 * (c - 1);
        }
        o[i] -= c << 16;
    }
}

fn sel25519(p: &mut Fe, q: &mut Fe, b: i64) {
    let c = !(b - 1);
    for i in 0..16 {
        let t = c & (p.0[i] ^ q.0[i]);
        p.0[i] ^= t;
        q.0[i] ^= t;
    }
}

impl Fe {
    pub const ZERO: Self = Self([0; 16]);
    pub const ONE: Self = Self([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);

    pub fn from_bytes(bytes: &[u8; 32]) -> Self {
        let mut o = [0i64; 16];
        for i in 0..16 {
            o[i] = (bytes[2 * i] as i64) + ((bytes[2 * i + 1] as i64) << 8);
        }
        o[15] &= 0x7FFF;
        Self(o)
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        let mut t = self.0;
        car25519(&mut t);
        car25519(&mut t);
        car25519(&mut t);

        for _ in 0..2 {
            let mut m = [0i64; 16];
            m[0] = t[0] - 0xFFED;
            for i in 1..15 {
                m[i] = t[i] - 0xFFFF - ((m[i - 1] >> 16) & 1);
                m[i - 1] &= 0xFFFF;
            }
            m[15] = t[15] - 0x7FFF - ((m[14] >> 16) & 1);
            let b = (m[15] >> 16) & 1;
            m[14] &= 0xFFFF;
            let mut ft = Fe(t);
            let mut fm = Fe(m);
            sel25519(&mut ft, &mut fm, 1 - b);
            t = ft.0;
        }

        let mut out = [0u8; 32];
        for i in 0..16 {
            out[2 * i] = (t[i] & 0xFF) as u8;
            out[2 * i + 1] = (t[i] >> 8) as u8;
        }
        out
    }

    pub fn add(self, rhs: Self) -> Self {
        let mut o = [0i64; 16];
        for i in 0..16 {
            o[i] = self.0[i] + rhs.0[i];
        }
        Self(o)
    }

    pub fn sub(self, rhs: Self) -> Self {
        let mut o = [0i64; 16];
        for i in 0..16 {
            o[i] = self.0[i] - rhs.0[i];
        }
        Self(o)
    }

    pub fn mul(self, rhs: Self) -> Self {
        let mut t = [0i64; 31];
        for i in 0..16 {
            for j in 0..16 {
                t[i + j] += self.0[i] * rhs.0[j];
            }
        }
        for i in 0..15 {
            t[i] += 38 * t[i + 16];
        }
        let mut o = [0i64; 16];
        o.copy_from_slice(&t[..16]);
        car25519(&mut o);
        car25519(&mut o);
        Self(o)
    }

    pub fn sq(self) -> Self {
        self.mul(self)
    }

    pub fn inv(self) -> Self {
        let mut c = self;
        for i in (0..=253).rev() {
            c = c.sq();
            if i != 2 && i != 4 {
                c = c.mul(self);
            }
        }
        c
    }
}

pub fn x25519(scalar: &[u8; 32], u_coord: &[u8; 32]) -> [u8; 32] {
    let mut k = *scalar;
    k[0] &= 248;
    k[31] &= 127;
    k[31] |= 64;

    let x1 = Fe::from_bytes(u_coord);
    let mut x2 = Fe::ONE;
    let mut z2 = Fe::ZERO;
    let mut x3 = x1;
    let mut z3 = Fe::ONE;
    let mut swap = 0i64;

    for t in (0..255).rev() {
        let kt = ((k[t >> 3] >> (t & 7)) & 1) as i64;
        swap ^= kt;
        sel25519(&mut x2, &mut x3, swap);
        sel25519(&mut z2, &mut z3, swap);
        swap = kt;

        let a = x2.add(z2);
        let aa = a.sq();
        let b = x2.sub(z2);
        let bb = b.sq();
        let e = aa.sub(bb);
        let c = x3.add(z3);
        let d = x3.sub(z3);
        let da = d.mul(a);
        let cb = c.mul(b);
        x3 = da.add(cb).sq();
        z3 = x1.mul(da.sub(cb).sq());
        x2 = aa.mul(bb);
        z2 = e.mul(aa.add(A24.mul(e)));
    }

    sel25519(&mut x2, &mut x3, swap);
    sel25519(&mut z2, &mut z3, swap);
    x2.mul(z2.inv()).to_bytes()
}

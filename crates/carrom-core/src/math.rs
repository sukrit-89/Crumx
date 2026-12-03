//! Deterministic integer/fixed-point math helpers (`no_std`).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FixedVec2 {
    pub x: i64,
    pub y: i64,
}

impl FixedVec2 {
    pub const ZERO: Self = Self { x: 0, y: 0 };

    #[inline]
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn add(self, other: Self) -> Self {
        Self {
            x: self.x.saturating_add(other.x),
            y: self.y.saturating_add(other.y),
        }
    }

    #[inline]
    pub fn sub(self, other: Self) -> Self {
        Self {
            x: self.x.saturating_sub(other.x),
            y: self.y.saturating_sub(other.y),
        }
    }

    #[inline]
    pub fn dot_i128(self, other: Self) -> i128 {
        (self.x as i128) * (other.x as i128) + (self.y as i128) * (other.y as i128)
    }

    #[inline]
    pub fn norm_sq_u128(self) -> u128 {
        let x = self.x as i128;
        let y = self.y as i128;
        (x * x + y * y) as u128
    }

    #[inline]
    pub fn norm(self) -> i64 {
        isqrt_u128(self.norm_sq_u128()) as i64
    }
}

/// Deterministic integer square root using binary digit-by-digit / Newton's method.
#[inline]
pub fn isqrt_u128(n: u128) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_isqrt_exact_and_floor() {
        assert_eq!(isqrt_u128(0), 0);
        assert_eq!(isqrt_u128(1), 1);
        assert_eq!(isqrt_u128(100), 10);
        assert_eq!(isqrt_u128(101), 10);
        assert_eq!(isqrt_u128(1_000_000_000_000), 1_000_000);
    }
}

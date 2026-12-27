use minimal_lexical::Float;
use std::ops::*;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
struct Custom(f64);

macro_rules! binary {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for Custom {
            type Output = Self;
            fn $method(self, rhs: Self) -> Self { Self(self.0 $op rhs.0) }
        }
    }
}
macro_rules! assign {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for Custom {
            fn $method(&mut self, rhs: Self) { self.0 $op rhs.0; }
        }
    }
}
binary!(Add, add, +);
binary!(Div, div, /);
binary!(Mul, mul, *);
binary!(Rem, rem, %);
binary!(Sub, sub, -);
assign!(AddAssign, add_assign, +=);
assign!(DivAssign, div_assign, /=);
assign!(MulAssign, mul_assign, *=);
assign!(RemAssign, rem_assign, %=);
assign!(SubAssign, sub_assign, -=);
impl Neg for Custom {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Float for Custom {
    const MAX_DIGITS: usize = <f64 as Float>::MAX_DIGITS;
    const SIGN_MASK: u64 = <f64 as Float>::SIGN_MASK;
    const EXPONENT_MASK: u64 = <f64 as Float>::EXPONENT_MASK;
    const HIDDEN_BIT_MASK: u64 = <f64 as Float>::HIDDEN_BIT_MASK;
    const MANTISSA_MASK: u64 = <f64 as Float>::MANTISSA_MASK;
    const MANTISSA_SIZE: i32 = <f64 as Float>::MANTISSA_SIZE;
    const EXPONENT_BIAS: i32 = <f64 as Float>::EXPONENT_BIAS;
    const DENORMAL_EXPONENT: i32 = <f64 as Float>::DENORMAL_EXPONENT;
    const MAX_EXPONENT: i32 = <f64 as Float>::MAX_EXPONENT;
    const CARRY_MASK: u64 = <f64 as Float>::CARRY_MASK;
    const MIN_EXPONENT_ROUND_TO_EVEN: i32 = <f64 as Float>::MIN_EXPONENT_ROUND_TO_EVEN;
    const MAX_EXPONENT_ROUND_TO_EVEN: i32 = <f64 as Float>::MAX_EXPONENT_ROUND_TO_EVEN;
    const MINIMUM_EXPONENT: i32 = <f64 as Float>::MINIMUM_EXPONENT;
    const SMALLEST_POWER_OF_TEN: i32 = <f64 as Float>::SMALLEST_POWER_OF_TEN;
    const LARGEST_POWER_OF_TEN: i32 = <f64 as Float>::LARGEST_POWER_OF_TEN;
    const MIN_EXPONENT_FAST_PATH: i32 = <f64 as Float>::MIN_EXPONENT_FAST_PATH;
    const MAX_EXPONENT_FAST_PATH: i32 = <f64 as Float>::MAX_EXPONENT_FAST_PATH;
    // The original Float was a safe, unsealed trait. Incorrect metadata must not permit
    // memory-unsafe operations in safe downstream callers.
    const MAX_EXPONENT_DISGUISED_FAST_PATH: i32 = 100;

    fn from_u64(value: u64) -> Self {
        Self(value as f64)
    }
    fn from_bits(value: u64) -> Self {
        Self(f64::from_bits(value))
    }
    fn to_bits(self) -> u64 {
        self.0.to_bits()
    }

    // Required unsafe method declaration; its body performs only safe operations.
    unsafe fn pow_fast_path(exponent: usize) -> Self {
        Self(10_f64.powi(exponent as i32))
    }
}
fn main() {
    let value = minimal_lexical::number::Number {
        mantissa: 1,
        exponent: 50,
        many_digits: false,
    };
    println!("{:?}", value.try_fast_path::<Custom>());
}

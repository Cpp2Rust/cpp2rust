// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [numeric.limits]
pub trait NumericLimits {
    fn min() -> Self;

    fn max() -> Self;
}

macro_rules! impl_numeric_limits {
    ($($ty:ty),* $(,)?) => {$(
        impl NumericLimits for $ty {
            fn min() -> Self {
                <$ty>::MIN
            }

            fn max() -> Self {
                <$ty>::MAX
            }
        }
    )*};
}

impl_numeric_limits!(
    u8, i8, u16, i16, u32, i32, u64, i64, u128, i128, usize, isize
);

macro_rules! impl_numeric_limits_float {
    ($($ty:ty),* $(,)?) => {$(
        impl NumericLimits for $ty {
            fn min() -> Self {
                <$ty>::MIN_POSITIVE
            }

            fn max() -> Self {
                <$ty>::MAX
            }
        }
    )*};
}

impl_numeric_limits_float!(f32, f64);

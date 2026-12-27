// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, Const, IsThreeWayComparable, LvalueRef, LvalueRefUnsafe, StrongOrdering,
    SynthThreeWay, SynthThreeWayResult, SynthThreeWayResultUnsafe, SynthThreeWayUnsafe, is_neq,
    synth_three_way, synth_three_way_unsafe,
};

// [container.opt.reqmts]/4: a <=> b compares the elements of two arrays of the
// same size with synth-three-way.
pub fn array_three_way<T: IsThreeWayComparable + ByteRepr>(
    a: LvalueRef<Const<Box<[T]>>>,
    b: LvalueRef<Const<Box<[T]>>>,
) -> SynthThreeWayResult<T>
where
    T::Type: SynthThreeWay<T>,
{
    let n = a.as_pointer().with(|elems| elems.len());
    let (a, b) = (a.as_pointer().decay(), b.as_pointer().decay());
    for i in 0..n {
        let order =
            synth_three_way::<T>(LvalueRef::bind(a.offset(i)), LvalueRef::bind(b.offset(i)));
        if is_neq(order) {
            return order;
        }
    }
    StrongOrdering::from(std::cmp::Ordering::Equal).into()
}

/// # Safety
/// `a` and `b` must refer to live arrays.
pub unsafe fn array_three_way_unsafe<T: IsThreeWayComparable, const N: usize>(
    a: LvalueRefUnsafe<Const<[T; N]>>,
    b: LvalueRefUnsafe<Const<[T; N]>>,
) -> SynthThreeWayResultUnsafe<T>
where
    T::Type: SynthThreeWayUnsafe<T>,
{
    let (a, b) = (a.as_const_ptr().cast::<T>(), b.as_const_ptr().cast::<T>());
    for i in 0..N {
        let order = unsafe {
            synth_three_way_unsafe::<T>(
                LvalueRefUnsafe::bind(a.add(i)),
                LvalueRefUnsafe::bind(b.add(i)),
            )
        };
        if is_neq(order) {
            return order;
        }
    }
    StrongOrdering::from(std::cmp::Ordering::Equal).into()
}

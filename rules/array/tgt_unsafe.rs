// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1<T1: DefaultConstructibleUnsafe, const T2: usize>() -> [T1; T2] {
    std::array::from_fn::<_, T2, _>(|_| <T1>::default_constructed())
}

fn t2() -> usize {
    0_usize
}

fn t3<T1>() -> T1 {
    unimplemented!()
}

fn t4<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t5<T1>() -> *const T1 {
    ::std::ptr::null()
}

fn t6<T2>() -> T2 {
    unimplemented!()
}

fn f1<T1, const T2: usize>(a0: [T1; T2]) -> *const T1 {
    a0.as_ptr()
}

fn f2<T1, const T2: usize>(a0: [T1; T2]) -> usize {
    T2
}

fn f3<T1, const T2: usize>(a0: &mut [T1; T2]) -> *mut T1 {
    a0.as_mut_ptr()
}

unsafe fn f4<T1: MoveConstructibleUnsafe, const T2: usize>(a0: &mut [T1; T2]) -> [T1; T2] {
    let mut __v = std::mem::MaybeUninit::<[T1; T2]>::uninit();
    let __p = __v.as_mut_ptr() as *mut T1;
    for __i in 0..T2 {
        (*__p.add(__i)).move_constructor(&mut a0[__i]);
    }
    __v.assume_init()
}

unsafe fn f5<'a, T1: MoveAssignableUnsafe, const T2: usize>(
    a0: &'a mut [T1; T2],
    a1: &mut [T1; T2],
) -> &'a mut [T1; T2] {
    for __i in 0..T2 {
        a0[__i].move_assign(&mut a1[__i]);
    }
    a0
}

fn f6<T1: Clone, const T2: usize>(a0: [T1; T2]) -> [T1; T2] {
    a0.clone()
}

unsafe fn f7<'a, T1: CopyAssignableUnsafe, const T2: usize>(
    a0: &'a mut [T1; T2],
    a1: &[T1; T2],
) -> &'a mut [T1; T2] {
    for __i in 0..T2 {
        a0[__i].copy_assign(&a1[__i]);
    }
    a0
}

fn f8<T1, const T2: usize>(a0: [T1; T2]) -> [T1; T2] {
    a0
}

fn f9<const T1: usize, T2, const T3: usize>(a0: &mut [T2; T3]) -> &mut T2 {
    &mut a0[T1]
}

fn f10<const T1: usize, T2, const T3: usize>(a0: &[T2; T3]) -> &T2 {
    &a0[T1]
}

fn f11<const T1: usize, T2, const T3: usize>(a0: &mut [T2; T3]) -> &mut T2 {
    &mut a0[T1]
}

fn f12<const T1: usize, T2, const T3: usize>(a0: &[T2; T3]) -> &T2 {
    &a0[T1]
}

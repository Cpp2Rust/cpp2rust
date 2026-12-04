// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t5<T1>() -> Vec<T1> {
    Default::default()
}

fn t9() -> usize {
    0_usize
}

fn t10<T1>() -> T1 {
    unimplemented!()
}

fn t11<T1>() -> Vec<T1> {
    Vec::new()
}

fn t6<T1>() -> *mut bool {
    ::std::ptr::null_mut()
}

fn t13<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t15<T1>() -> *mut bool {
    ::std::ptr::null_mut()
}

fn t16<T1>() -> bool {
    false
}

fn t14<T1>() -> *const T1 {
    ::std::ptr::null()
}

fn f38(a0: usize, a1: bool) -> Vec<bool> {
    Vec::from_fn(a0, |_| a1)
}

unsafe fn f40<T1>(a0: Vec<T1>) -> *const T1 {
    a0.as_ptr().add(a0.len())
}

unsafe fn f47(a0: *mut bool) -> bool {
    *a0
}

fn f60<T1>(a0: &mut Vec<T1>, a1: UnsafeRandomAccessIterator<T1>) -> UnsafeRandomAccessIterator<T1> {
    let pos = a1.iter_distance(&UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr())) as usize;
    a0.remove(pos);
    a1
}

fn f61<T1>(a0: Vec<T1>) -> usize {
    a0.len()
}

fn f62<T1>(a0: Vec<T1>) -> bool {
    a0.is_empty()
}

fn f63<T1>() -> Vec<T1> {
    Vec::new()
}

fn f64<T1>(a0: &mut Vec<T1>) {
    a0.pop();
}

fn f65<T1>(a0: &mut Vec<T1>) -> *mut T1 {
    a0.as_mut_ptr()
}

fn f66<T1>(a0: &mut Vec<T1>, a1: usize) -> &mut T1 {
    &mut a0[a1]
}

fn f67<T1: DefaultConstructibleUnsafe>(a0: usize) -> Vec<T1> {
    Vec::from_fn(a0, |_| <T1>::default_constructed())
}

fn f68<T1>(a0: &mut Vec<T1>) -> &mut T1 {
    &mut a0[0]
}

fn f69<T1>(a0: &mut Vec<T1>) -> &mut T1 {
    let __n = a0.len() - 1;
    &mut a0[__n]
}

fn f70<T1>(a0: Vec<T1>) -> usize {
    a0.capacity()
}

fn f71<T1>(a0: &mut Vec<T1>, a1: usize) {
    if a1 > a0.capacity() as usize {
        let len_0 = a0.len();
        a0.reserve_exact(a1 - len_0 as usize);
    }
}

fn f72<T1>(a0: &mut Vec<T1>) -> UnsafeRandomAccessIterator<T1> {
    a0.begin()
}

unsafe fn f73<T1: MoveConstructibleUnsafe>(a0: &mut Vec<T1>, a1: *mut T1) {
    a0.push_moved(a1)
}

fn f74<T1: DefaultConstructibleUnsafe>(a0: &mut Vec<T1>, a1: usize) {
    a0.resize_with(a1, || <T1>::default_constructed())
}

fn f75<T1>(a0: &mut Vec<T1>) {
    a0.clear()
}

fn f76<T1>(a0: &mut Vec<T1>) -> UnsafeRandomAccessIterator<T1> {
    a0.end()
}

// The insertion may reallocate, so a1 may no longer point into a0.
unsafe fn f77<T1: MoveConstructibleUnsafe>(
    a0: &mut Vec<T1>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: *mut T1,
) -> UnsafeRandomAccessIterator<T1> {
    let pos = a1.iter_distance(&UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr())) as usize;
    UnsafeRandomAccessIterator::Vec(a0.insert_mut(pos, move_constructed_unsafe(&mut *a2)))
}

unsafe fn f78<T1: CopyConstructibleUnsafe>(a0: usize, a1: *const T1) -> Vec<T1> {
    Vec::from_fn(a0, |_| copy_constructed_unsafe(a1))
}

// The insertion may reallocate, so a1 may no longer point into a0.
unsafe fn f79<T1: CopyConstructibleUnsafe>(
    a0: &mut Vec<T1>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: *const T1,
) -> UnsafeRandomAccessIterator<T1> {
    let pos = a1.iter_distance(&UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr())) as usize;
    UnsafeRandomAccessIterator::Vec(a0.insert_mut(pos, copy_constructed_unsafe(a2)))
}

unsafe fn f80<T1: CopyConstructibleUnsafe>(a0: &mut Vec<T1>, a1: *const T1) {
    a0.push_copied(a1)
}

fn f91<T1>(a0: Vec<T1>) -> Vec<T1> {
    a0
}

unsafe fn f92<
    T1: ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<T4>>,)> + ZeroInitializationUnsafe,
    T2,
    T3: UnsafeCppInputIterator<T4>,
    T4,
>(
    a0: T3,
    a1: T3,
) -> Vec<T1> {
    let mut __v: Vec<T1> = Vec::new();
    let mut __it = a0;
    while ConvertibleToUnsafe::<bool>::convert_value(
        <T3 as WeaklyEqualityComparableWithUnsafe>::not_equal(
            LvalueRefUnsafe::<Const<T3>>::bind(&raw const __it),
            LvalueRefUnsafe::<Const<T3>>::bind(&raw const a1),
        ),
    ) {
        __v.push(ZeroInitializationUnsafe::zero_init());
        ConstructibleFromUnsafe::construct(
            __v.as_mut_ptr().add(__v.len() - 1),
            (LvalueRefUnsafe::<Const<T4>>::bind(__it.iter_deref()),),
        );
        __it.iter_inc();
    }
    __v
}

fn f93<T1>(a0: &mut Vec<T1>) -> *const T1 {
    a0.as_ptr()
}

fn f95<T1>(a0: Vec<T1>) -> UnsafeRandomAccessIterator<T1> {
    a0.begin()
}

fn f96<T1>(a0: Vec<T1>) -> UnsafeRandomAccessIterator<T1> {
    a0.end()
}

fn f97<T1>(a0: &mut Vec<T1>, a1: &mut Vec<T1>) {
    std::mem::swap(&mut *a0, &mut *a1)
}

fn f98<T1>(a0: &Vec<T1>, a1: usize) -> &T1 {
    &a0[a1]
}

fn f99<T1>(a0: &Vec<T1>) -> &T1 {
    let __n = a0.len() - 1;
    &a0[__n]
}

unsafe fn f101<
    T1: ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<T4>>,)> + ZeroInitializationUnsafe,
    T2,
    T3: UnsafeCppInputIterator<T4>,
    T4,
>(
    a0: &mut Vec<T1>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: T3,
    a3: T3,
) -> UnsafeRandomAccessIterator<T1> {
    let __off = a1.iter_distance(&UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr())) as usize;
    let mut __tmp: Vec<T1> = Vec::new();
    let mut __it = a2;
    while ConvertibleToUnsafe::<bool>::convert_value(
        <T3 as WeaklyEqualityComparableWithUnsafe>::not_equal(
            LvalueRefUnsafe::<Const<T3>>::bind(&raw const __it),
            LvalueRefUnsafe::<Const<T3>>::bind(&raw const a3),
        ),
    ) {
        __tmp.push(ZeroInitializationUnsafe::zero_init());
        ConstructibleFromUnsafe::construct(
            __tmp.as_mut_ptr().add(__tmp.len() - 1),
            (LvalueRefUnsafe::<Const<T4>>::bind(__it.iter_deref()),),
        );
        __it.iter_inc();
    }
    a0.splice(__off..__off, __tmp);
    UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr().add(__off))
}

// The value is copied before the vector grows, as a2 may point into it.
unsafe fn f102<T1: CopyConstructibleUnsafe>(a0: &mut Vec<T1>, a1: usize, a2: *const T1) {
    if a1 <= a0.len() {
        a0.truncate(a1);
        return;
    }
    let __a2: T1 = copy_constructed_unsafe(a2);
    a0.resize_with(a1 - 1, || copy_constructed_unsafe(&__a2));
    a0.push(__a2)
}

unsafe fn f103<'a, T1>(a0: &'a mut Vec<T1>, a1: &mut Vec<T1>) -> &'a mut Vec<T1> {
    *a0 = move_constructed_unsafe(&mut *a1);
    a0
}

fn f104<T1>(a0: Vec<T1>) -> UnsafeRandomAccessIterator<T1> {
    a0.end()
}

unsafe fn f105<'a, T1: CopyConstructibleUnsafe>(
    a0: &'a mut Vec<T1>,
    a1: *const Vec<T1>,
) -> &'a mut Vec<T1> {
    CopyAssignableUnsafe::copy_assign(&raw mut *a0, LvalueRefUnsafe::bind(a1));
    a0
}

fn f106<T1>(a0: &mut Vec<T1>) {
    a0.shrink_to_fit()
}

unsafe fn f108<T1>(a0: &mut Vec<T1>) -> Vec<T1> {
    move_constructed_unsafe(&mut *a0)
}

unsafe fn f110<T1: CopyConstructibleUnsafe>(a0: *const Vec<T1>) -> Vec<T1> {
    copy_constructed_unsafe(a0)
}

fn f114<T1>(a0: &mut Vec<T1>, init: T1) -> &mut T1 {
    a0.push_mut(init)
}

fn f122<T1>(a0: &mut Vec<T1>, init: T1) {
    a0.push(init)
}

unsafe fn f115<T1: CopyConstructibleUnsafe>(
    a0: &mut Vec<T1>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: usize,
    a3: *const T1,
) -> UnsafeRandomAccessIterator<T1> {
    let __off = a1.iter_distance(&UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr())) as usize;
    a0.splice(
        __off..__off,
        (0..a2)
            .map(|_| copy_constructed_unsafe(a3))
            .collect::<Vec<T1>>(),
    );
    UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr().add(__off))
}

unsafe fn f116<T1>(
    a0: &mut Vec<T1>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: Vec<T1>,
) -> UnsafeRandomAccessIterator<T1> {
    let __off = a1.iter_distance(&UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr())) as usize;
    a0.splice(__off..__off, a2);
    UnsafeRandomAccessIterator::Vec(a0.as_mut_ptr().add(__off))
}

fn f117(a0: *mut bool) -> *mut bool {
    a0
}

fn f118<T1>(a0: &mut Vec<bool>, a1: usize) -> *mut bool {
    (&mut (a0)[a1] as *mut bool)
}

unsafe fn f119(a0: *mut bool, a1: bool) -> *mut bool {
    *a0 = a1;
    a0
}

unsafe fn f120(a0: *mut bool, a1: bool) -> *mut bool {
    *a0 = a1;
    a0
}

unsafe fn f121(a0: *mut bool, a1: *mut bool) -> *mut bool {
    *a0 = *a1;
    a0
}

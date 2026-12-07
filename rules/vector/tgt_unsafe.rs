// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::unsafe_model::*;

unsafe fn t5<T1, T2>() -> UnsafeCxxVector<T1, T2> {
    ZeroInitialization::zero_init()
}

fn t9() -> usize {
    0_usize
}

fn t10<T1>() -> T1 {
    unimplemented!()
}

unsafe fn t11<T1>() -> UnsafeCxxVector<T1, UnsafeCxxStdAllocator<T1>> {
    ZeroInitialization::zero_init()
}

unsafe fn t17<T1>() -> UnsafeCxxStdAllocator<T1> {
    ZeroInitialization::zero_init()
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

unsafe fn f38(
    a0: usize,
    a1: LvalueRef<Const<bool>>,
) -> UnsafeCxxVector<bool, UnsafeCxxStdAllocator<bool>> {
    let mut __v: UnsafeCxxVector<bool, UnsafeCxxStdAllocator<bool>> =
        ZeroInitialization::zero_init();
    Constructor::constructor(&raw mut __v, (a0, a1));
    __v
}

unsafe fn f40<T1>(a0: Vec<T1>) -> *const T1 {
    a0.as_ptr().add(a0.len())
}

unsafe fn f47(a0: *mut bool) -> bool {
    *a0
}

unsafe fn f60<T1: MoveAssignable + Destructible + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: UnsafeRandomAccessIterator<T1>,
) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::erase(a0, a1)
}

unsafe fn f61<T1, T2>(a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>) -> usize {
    UnsafeCxxVector::size(a0)
}

unsafe fn f62<T1, T2>(a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>) -> bool {
    UnsafeCxxVector::empty(a0)
}

unsafe fn f63<T1, T2>() -> UnsafeCxxVector<T1, T2> {
    let mut __v: UnsafeCxxVector<T1, T2> = ZeroInitialization::zero_init();
    DefaultConstructible::default_constructor(&raw mut __v);
    __v
}

unsafe fn f64<T1: Destructible + ZeroInitialization, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>) {
    UnsafeCxxVector::pop_back(a0)
}

unsafe fn f65<T1, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>) -> *mut T1 {
    UnsafeCxxVector::data(a0)
}

unsafe fn f66<'a, T1, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>, a1: usize) -> &'a mut T1 {
    &mut *UnsafeCxxVector::at(a0, a1)
}

unsafe fn f67<T1: DefaultConstructible + ZeroInitialization, T2>(
    a0: usize,
) -> UnsafeCxxVector<T1, T2> {
    let mut __v: UnsafeCxxVector<T1, T2> = ZeroInitialization::zero_init();
    Constructor::constructor(&raw mut __v, (a0,));
    __v
}

unsafe fn f68<'a, T1, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>) -> &'a mut T1 {
    &mut *UnsafeCxxVector::front(a0)
}

unsafe fn f69<'a, T1, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>) -> &'a mut T1 {
    &mut *UnsafeCxxVector::back(a0)
}

unsafe fn f70<T1, T2>(a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>) -> usize {
    UnsafeCxxVector::capacity(a0)
}

unsafe fn f71<T1: Destructible + MoveConstructible + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: usize,
) {
    UnsafeCxxVector::reserve(a0, a1)
}

unsafe fn f72<T1, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::begin(a0)
}

unsafe fn f73<T1: Destructible + MoveConstructible + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: RvalueRef<T1>,
) {
    UnsafeCxxVector::push_back_rvalue(a0, a1)
}

unsafe fn f74<
    T1: Destructible + DefaultConstructible + MoveConstructible + ZeroInitialization,
    T2,
>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: usize,
) {
    UnsafeCxxVector::resize(a0, a1)
}

unsafe fn f75<T1: Destructible + ZeroInitialization, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>) {
    UnsafeCxxVector::clear(a0)
}

unsafe fn f76<T1, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::end(a0)
}

unsafe fn f77<T1: Destructible + MoveConstructible + MoveAssignable + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: RvalueRef<T1>,
) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::insert_rvalue(a0, a1, a2)
}

unsafe fn f78<T1: CopyConstructible + ZeroInitialization, T2>(
    a0: usize,
    a1: LvalueRef<Const<T1>>,
) -> UnsafeCxxVector<T1, T2> {
    let mut __v: UnsafeCxxVector<T1, T2> = ZeroInitialization::zero_init();
    Constructor::constructor(&raw mut __v, (a0, a1));
    __v
}

unsafe fn f79<T1: Destructible + CopyConstructible + MoveAssignable + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: LvalueRef<Const<T1>>,
) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::insert(a0, a1, a2)
}

unsafe fn f80<T1: Destructible + CopyConstructible + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: LvalueRef<Const<T1>>,
) {
    UnsafeCxxVector::push_back(a0, a1)
}

unsafe fn f91<T1: CopyConstructible + ZeroInitialization, T2>(
    a0: UnsafeCxxInitializerList<T1>,
) -> UnsafeCxxVector<T1, T2> {
    let mut __list = a0;
    let mut __v: UnsafeCxxVector<T1, T2> = ZeroInitialization::zero_init();
    Constructor::constructor(&raw mut __v, (ParameterObject::bind(&raw mut __list),));
    __v
}

unsafe fn f92<
    T1: ConstructibleFrom<(LvalueRef<Const<T4>>,)>
        + MoveConstructible
        + MoveAssignable
        + Destructible
        + ZeroInitialization,
    T2,
    T3: UnsafeCppInputIterator<T4>,
    T4,
>(
    a0: T3,
    a1: T3,
) -> UnsafeCxxVector<T1, T2> {
    let mut __v: UnsafeCxxVector<T1, T2> = ZeroInitialization::zero_init();
    Constructor::constructor(&raw mut __v, ());
    UnsafeCxxVector::<T1, T2>::insert_iterators(
        LvalueRef::bind(&raw mut __v),
        UnsafeCxxVector::<T1, T2>::end(LvalueRef::bind(&raw mut __v)),
        a0,
        a1,
    );
    __v
}

unsafe fn f93<T1, T2>(a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>) -> *const T1 {
    UnsafeCxxVector::data_const(a0)
}

unsafe fn f95<T1, T2>(
    a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>,
) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::begin_const(a0)
}

unsafe fn f96<T1, T2>(
    a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>,
) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::end_const(a0)
}

unsafe fn f97<T1, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: LvalueRef<UnsafeCxxVector<T1, T2>>,
) {
    Swappable::swap(LvalueRef::<UnsafeCxxVector<T1, T2>>::as_ptr(&a0), a1)
}

unsafe fn f98<'a, T1, T2>(a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>, a1: usize) -> &'a T1 {
    &*UnsafeCxxVector::at_const(a0, a1)
}

unsafe fn f99<'a, T1, T2>(a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>) -> &'a T1 {
    &*UnsafeCxxVector::back_const(a0)
}

unsafe fn f101<
    T1: ConstructibleFrom<(LvalueRef<Const<T4>>,)>
        + MoveConstructible
        + MoveAssignable
        + Destructible
        + ZeroInitialization,
    T2,
    T3: UnsafeCppInputIterator<T4>,
    T4,
>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: T3,
    a3: T3,
) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::insert_iterators(a0, a1, a2, a3)
}

unsafe fn f102<T1: Destructible + CopyConstructible + MoveAssignable + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: usize,
    a2: LvalueRef<Const<T1>>,
) {
    UnsafeCxxVector::resize_value(a0, a1, a2)
}

unsafe fn f103<'a, T1: Destructible, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: RvalueRef<UnsafeCxxVector<T1, T2>>,
) -> &'a mut UnsafeCxxVector<T1, T2> {
    MoveAssignable::move_assign(LvalueRef::<UnsafeCxxVector<T1, T2>>::as_ptr(&a0), a1);
    &mut *LvalueRef::<UnsafeCxxVector<T1, T2>>::as_ptr(&a0)
}

unsafe fn f104<T1, T2>(
    a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>,
) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::end_const(a0)
}

unsafe fn f105<'a, T1: Destructible + CopyConstructible + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>,
) -> &'a mut UnsafeCxxVector<T1, T2> {
    CopyAssignable::copy_assign(LvalueRef::<UnsafeCxxVector<T1, T2>>::as_ptr(&a0), a1);
    &mut *LvalueRef::<UnsafeCxxVector<T1, T2>>::as_ptr(&a0)
}

unsafe fn f106<T1: Destructible + MoveConstructible + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
) {
    UnsafeCxxVector::shrink_to_fit(a0)
}

unsafe fn f108<T1, T2>(a0: RvalueRef<UnsafeCxxVector<T1, T2>>) -> UnsafeCxxVector<T1, T2> {
    let mut __v: UnsafeCxxVector<T1, T2> = ZeroInitialization::zero_init();
    MoveConstructible::move_constructor(&raw mut __v, a0);
    __v
}

unsafe fn f110<T1: CopyConstructible + ZeroInitialization, T2>(
    a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>,
) -> UnsafeCxxVector<T1, T2> {
    let mut __v: UnsafeCxxVector<T1, T2> = ZeroInitialization::zero_init();
    CopyConstructible::copy_constructor(&raw mut __v, a0);
    __v
}

unsafe fn f114<'a, T1: Destructible + MoveConstructible + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    init: T1,
) -> &'a mut T1 {
    let mut __init: T1 = init;
    let __elem = UnsafeCxxVector::emplace_back(a0, (RvalueRef::<T1>::bind(&raw mut __init),));
    Destructible::destroy(&raw mut __init);
    &mut *__elem
}

unsafe fn f122<T1: Destructible + MoveConstructible + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    init: T1,
) {
    let mut __init: T1 = init;
    UnsafeCxxVector::push_back_rvalue(a0, RvalueRef::<T1>::bind(&raw mut __init));
    Destructible::destroy(&raw mut __init);
}

unsafe fn f115<T1: Destructible + CopyConstructible + MoveAssignable + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: usize,
    a3: LvalueRef<Const<T1>>,
) -> UnsafeRandomAccessIterator<T1> {
    UnsafeCxxVector::insert_fill(a0, a1, a2, a3)
}

unsafe fn f116<T1: Destructible + CopyConstructible + MoveAssignable + ZeroInitialization, T2>(
    a0: LvalueRef<UnsafeCxxVector<T1, T2>>,
    a1: UnsafeRandomAccessIterator<T1>,
    a2: UnsafeCxxInitializerList<T1>,
) -> UnsafeRandomAccessIterator<T1> {
    let mut __list = a2;
    UnsafeCxxVector::insert_list(a0, a1, ParameterObject::bind(&raw mut __list))
}

fn f117(a0: *mut bool) -> *mut bool {
    a0
}

unsafe fn f118<T1>(a0: LvalueRef<UnsafeCxxVector<bool, T1>>, a1: usize) -> *mut bool {
    UnsafeCxxVector::element(a0, a1)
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

unsafe fn f123<'a, T1, T2>(a0: LvalueRef<UnsafeCxxVector<T1, T2>>, a1: usize) -> &'a mut T1 {
    &mut *UnsafeCxxVector::element(a0, a1)
}

unsafe fn f124<'a, T1, T2>(a0: LvalueRef<Const<UnsafeCxxVector<T1, T2>>>, a1: usize) -> &'a T1 {
    &*UnsafeCxxVector::element_const(a0, a1)
}

unsafe fn f125<T1>(a0: LvalueRef<Const<UnsafeCxxVector<bool, T1>>>, a1: usize) -> bool {
    *UnsafeCxxVector::element_const(a0, a1)
}

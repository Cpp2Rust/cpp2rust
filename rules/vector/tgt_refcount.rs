// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t5<T1, T2>() -> CxxVector<T1, T2> {
    CxxVector::zero_init()
}

fn t11<T1>() -> CxxVector<T1, CxxStdAllocator<T1>> {
    CxxVector::zero_init()
}

fn t17<T1>() -> CxxStdAllocator<T1> {
    CxxStdAllocator::zero_init()
}

fn t6<T1>() -> Ptr<bool> {
    Ptr::null()
}

fn t15<T1>() -> Ptr<bool> {
    Ptr::null()
}

fn t13<T1>() -> Ptr<T1> {
    Ptr::null()
}

fn t14<T1>() -> Ptr<T1> {
    Ptr::null()
}

fn f38(a0: usize, a1: LvalueRef<Const<bool>>) -> CxxVector<bool, CxxStdAllocator<bool>> {
    object!(__v, CxxVector<bool, CxxStdAllocator<bool>>, |__this| Constructor::constructor(
        __this,
        (a0, a1)
    ));
    move_constructed(&__v.as_pointer())
}

fn f40<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0.to_end()
}

fn f47(a0: Ptr<bool>) -> bool {
    a0.read()
}

fn f60<T1: MoveAssignable + Destructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RandomAccessIterator<T1>,
) -> RandomAccessIterator<T1> {
    CxxVector::erase(a0, a1)
}

fn f61<T1: 'static, T2: 'static>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> usize {
    CxxVector::size(a0)
}

fn f62<T1: 'static, T2: 'static>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> bool {
    CxxVector::empty(a0)
}

fn f63<T1: Destructible + ZeroInitialization + ByteRepr, T2: 'static>() -> CxxVector<T1, T2> {
    object!(__v, CxxVector<T1, T2>);
    move_constructed(&__v.as_pointer())
}

fn f64<T1: Destructible + ZeroInitialization + ByteRepr, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::pop_back(a0)
}

fn f65<T1: 'static, T2: 'static>(a0: LvalueRef<CxxVector<T1, T2>>) -> Ptr<T1> {
    CxxVector::data(a0)
}

fn f66<T1: 'static, T2: 'static>(a0: LvalueRef<CxxVector<T1, T2>>, a1: usize) -> Ptr<T1> {
    CxxVector::at(a0, a1)
}

fn f67<T1: Destructible + DefaultConstructible + ZeroInitialization + 'static, T2: 'static>(
    a0: usize,
) -> CxxVector<T1, T2> {
    object!(__v, CxxVector<T1, T2>, |__this| Constructor::constructor(__this, (a0,)));
    move_constructed(&__v.as_pointer())
}

fn f68<T1: 'static, T2: 'static>(a0: LvalueRef<CxxVector<T1, T2>>) -> Ptr<T1> {
    CxxVector::front(a0)
}

fn f69<T1: 'static, T2: 'static>(a0: LvalueRef<CxxVector<T1, T2>>) -> Ptr<T1> {
    CxxVector::back(a0)
}

fn f70<T1: 'static, T2: 'static>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> usize {
    CxxVector::capacity(a0)
}

fn f71<T1: Destructible + MoveConstructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
) {
    CxxVector::reserve(a0, a1)
}

fn f72<T1: 'static, T2: 'static>(a0: LvalueRef<CxxVector<T1, T2>>) -> RandomAccessIterator<T1> {
    CxxVector::begin(a0)
}

fn f73<T1: Destructible + MoveConstructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RvalueRef<T1>,
) {
    CxxVector::push_back_rvalue(a0, a1)
}

fn f74<
    T1: Destructible + DefaultConstructible + MoveConstructible + ZeroInitialization,
    T2: 'static,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
) {
    CxxVector::resize(a0, a1)
}

fn f75<T1: Destructible + ZeroInitialization + ByteRepr, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::clear(a0)
}

fn f76<T1: 'static, T2: 'static>(a0: LvalueRef<CxxVector<T1, T2>>) -> RandomAccessIterator<T1> {
    CxxVector::end(a0)
}

fn f77<T1: Destructible + MoveConstructible + MoveAssignable + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RandomAccessIterator<T1>,
    a2: RvalueRef<T1>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert_rvalue(a0, a1, a2)
}

fn f78<T1: Destructible + CopyConstructible + ZeroInitialization, T2: 'static>(
    a0: usize,
    a1: LvalueRef<Const<T1>>,
) -> CxxVector<T1, T2> {
    object!(__v, CxxVector<T1, T2>, |__this| Constructor::constructor(
        __this,
        (a0, a1)
    ));
    move_constructed(&__v.as_pointer())
}

fn f79<T1: Destructible + CopyConstructible + MoveAssignable + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RandomAccessIterator<T1>,
    a2: LvalueRef<Const<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert(a0, a1, a2)
}

fn f80<T1: Destructible + CopyConstructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<T1>>,
) {
    CxxVector::push_back(a0, a1)
}

fn f91<T1: Destructible + CopyConstructible + ZeroInitialization, T2: 'static>(
    a0: CxxInitializerList<T1>,
) -> CxxVector<T1, T2> {
    let __list: Value<CxxInitializerList<T1>> = Rc::new(RefCell::new(a0));
    object!(__v, CxxVector<T1, T2>, |__this| Constructor::constructor(
        __this,
        (ParameterObject::bind(__list.as_pointer()),)
    ));
    move_constructed(&__v.as_pointer())
}

fn f92<
    T1: ConstructibleFrom<(LvalueRef<Const<T4>>,)>
        + MoveConstructible
        + MoveAssignable
        + Destructible
        + ZeroInitialization
        + ByteRepr,
    T2: 'static,
    T3: CppInputIterator<T4>,
    T4: ByteRepr,
>(
    a0: T3,
    a1: T3,
) -> CxxVector<T1, T2> {
    object!(__v, CxxVector<T1, T2>);
    CxxVector::insert_iterators(
        LvalueRef::bind(__v.as_pointer()),
        CxxVector::end(LvalueRef::bind(__v.as_pointer())),
        a0,
        a1,
    );
    move_constructed(&__v.as_pointer())
}

fn f93<T1: 'static, T2: 'static>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> Ptr<T1> {
    CxxVector::data_const(a0)
}

fn f95<T1: 'static, T2: 'static>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> RandomAccessIterator<T1> {
    CxxVector::begin_const(a0)
}

fn f96<T1: 'static, T2: 'static>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> RandomAccessIterator<T1> {
    CxxVector::end_const(a0)
}

fn f97<T1: 'static, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<CxxVector<T1, T2>>,
) {
    Swappable::swap(LvalueRef::<CxxVector<T1, T2>>::as_pointer(&a0), a1)
}

fn f98<T1: 'static, T2: 'static>(a0: LvalueRef<Const<CxxVector<T1, T2>>>, a1: usize) -> Ptr<T1> {
    CxxVector::at_const(a0, a1)
}

fn f99<T1: 'static, T2: 'static>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> Ptr<T1> {
    CxxVector::back_const(a0)
}

fn f101<
    T1: ConstructibleFrom<(LvalueRef<Const<T4>>,)>
        + MoveConstructible
        + MoveAssignable
        + Destructible
        + ZeroInitialization
        + ByteRepr,
    T2: 'static,
    T3: CppInputIterator<T4>,
    T4: ByteRepr,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RandomAccessIterator<T1>,
    a2: T3,
    a3: T3,
) -> RandomAccessIterator<T1> {
    CxxVector::insert_iterators(a0, a1, a2, a3)
}

fn f102<T1: Destructible + CopyConstructible + MoveAssignable + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
    a2: LvalueRef<Const<T1>>,
) {
    CxxVector::resize_value(a0, a1, a2)
}

fn f103<T1: Destructible + 'static, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RvalueRef<CxxVector<T1, T2>>,
) -> Ptr<CxxVector<T1, T2>> {
    MoveAssignable::move_assign(LvalueRef::<CxxVector<T1, T2>>::as_pointer(&a0), a1)
}

fn f104<T1: 'static, T2: 'static>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> RandomAccessIterator<T1> {
    CxxVector::end_const(a0)
}

fn f105<T1: Destructible + CopyConstructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> Ptr<CxxVector<T1, T2>> {
    CopyAssignable::copy_assign(LvalueRef::<CxxVector<T1, T2>>::as_pointer(&a0), a1)
}

fn f106<T1: Destructible + MoveConstructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::shrink_to_fit(a0)
}

fn f108<T1: Destructible + 'static, T2: 'static>(
    a0: RvalueRef<CxxVector<T1, T2>>,
) -> CxxVector<T1, T2> {
    object!(__v, CxxVector<T1, T2>, |__this| MoveConstructible::move_constructor(
        __this, a0
    ));
    move_constructed(&__v.as_pointer())
}

fn f110<T1: Destructible + CopyConstructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> CxxVector<T1, T2> {
    object!(__v, CxxVector<T1, T2>, |__this| CopyConstructible::copy_constructor(
        __this, a0
    ));
    move_constructed(&__v.as_pointer())
}

fn f114<T1: Destructible + MoveConstructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    init: T1,
) -> Ptr<T1> {
    let __init: Value<T1> = Rc::new(RefCell::new(init));
    object!(@guard __init);
    CxxVector::emplace_back(a0, (RvalueRef::<T1>::bind(__init.as_pointer()),))
}

fn f122<T1: Destructible + MoveConstructible + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    init: T1,
) {
    let __init: Value<T1> = Rc::new(RefCell::new(init));
    object!(@guard __init);
    CxxVector::push_back_rvalue(a0, RvalueRef::<T1>::bind(__init.as_pointer()))
}

fn f115<T1: Destructible + CopyConstructible + MoveAssignable + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RandomAccessIterator<T1>,
    a2: usize,
    a3: LvalueRef<Const<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert_fill(a0, a1, a2, a3)
}

fn f116<T1: Destructible + CopyConstructible + MoveAssignable + ZeroInitialization, T2: 'static>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RandomAccessIterator<T1>,
    a2: CxxInitializerList<T1>,
) -> RandomAccessIterator<T1> {
    let __list: Value<CxxInitializerList<T1>> = Rc::new(RefCell::new(a2));
    CxxVector::insert_list(a0, a1, ParameterObject::bind(__list.as_pointer()))
}

fn f118<T1: 'static>(a0: LvalueRef<CxxVector<bool, T1>>, a1: usize) -> Ptr<bool> {
    CxxVector::element(a0, a1)
}

fn f119(a0: Ptr<bool>, a1: bool) -> Ptr<bool> {
    a0.write(a1);
    a0
}

fn f120(a0: Ptr<bool>, a1: bool) -> Ptr<bool> {
    a0.write(a1);
    a0
}

fn f121(a0: Ptr<bool>, a1: Ptr<bool>) -> Ptr<bool> {
    a0.write(a1.read());
    a0
}

fn f123<T1: 'static, T2: 'static>(a0: LvalueRef<CxxVector<T1, T2>>, a1: usize) -> Ptr<T1> {
    CxxVector::element(a0, a1)
}

fn f124<T1: 'static, T2: 'static>(a0: LvalueRef<Const<CxxVector<T1, T2>>>, a1: usize) -> Ptr<T1> {
    CxxVector::element_const(a0, a1)
}

fn f125<T1: 'static>(a0: LvalueRef<Const<CxxVector<bool, T1>>>, a1: usize) -> bool {
    CxxVector::element_const(a0, a1).read()
}

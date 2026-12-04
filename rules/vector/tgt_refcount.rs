// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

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

fn f40<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0.to_end()
}

fn f47(a0: Ptr<bool>) -> bool {
    a0.read()
}

fn f60<T1: ByteRepr>(a0: Ptr<Vec<T1>>, a1: RandomAccessIterator<T1>) -> RandomAccessIterator<T1> {
    a0.with_mut(|__v: &mut Vec<T1>| __v.remove(a1.index()));
    a1
}

fn f65<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f66<T1>(a0: &mut Vec<T1>, a1: usize) -> &mut T1 {
    if a1 >= a0.len() {
        panic!("out of bounds access")
    }
    &mut a0[a1]
}

fn f68<T1>(a0: &mut Vec<T1>) -> &mut T1 {
    &mut a0[0]
}

fn f69<T1>(a0: &mut Vec<T1>) -> &mut T1 {
    let __n = a0.len() - 1;
    &mut a0[__n]
}

fn f72<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.begin()
}

// The element is constructed in place, after the push, so the source may be in
// the vector.
fn f73<T1: MoveConstructible + ZeroInitialization + ByteRepr>(a0: Ptr<Vec<T1>>, a1: Ptr<T1>) {
    MoveConstructible::push_moved(&a0, a1)
}

fn f76<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.end()
}

// The source is read before the vector is borrowed, as it may be in the same
// object.
fn f77<T1: MoveConstructible + ZeroInitialization + ByteRepr>(
    a0: &mut Vec<T1>,
    a1: RandomAccessIterator<T1>,
    a2: Ptr<T1>,
) -> RandomAccessIterator<T1> {
    let __a2 = move_constructed(&a2);
    a0.insert(a1.index(), __a2);
    a1
}

fn f78<T1: CopyConstructible + ZeroInitialization>(a0: usize, a1: Ptr<T1>) -> Vec<T1> {
    (0..a0).map(|_| copy_constructed(a1.clone())).collect()
}

fn f79<T1: CopyConstructible + ZeroInitialization + ByteRepr>(
    a0: &mut Vec<T1>,
    a1: RandomAccessIterator<T1>,
    a2: Ptr<T1>,
) -> RandomAccessIterator<T1> {
    let __a2 = copy_constructed(a2);
    a0.insert(a1.index(), __a2);
    a1
}

fn f80<T1: CopyConstructible + ZeroInitialization + ByteRepr>(a0: Ptr<Vec<T1>>, a1: Ptr<T1>) {
    CopyConstructible::push_copied(&a0, a1)
}

fn f92<
    T1: ConstructibleFrom<(LvalueRef<Const<T4>>,)> + ZeroInitialization + ByteRepr,
    T2,
    T3: CppInputIterator<T4>,
    T4: ByteRepr,
>(
    a0: T3,
    a1: T3,
) -> Vec<T1> {
    let __v: Value<Vec<T1>> = Rc::new(RefCell::new(Vec::new()));
    let __it: Value<T3> = Rc::new(RefCell::new(a0));
    let __last: Value<T3> = Rc::new(RefCell::new(a1));
    while ConvertibleTo::<bool>::convert_value(<T3 as WeaklyEqualityComparableWith>::not_equal(
        LvalueRef::<Const<T3>>::bind(__it.as_pointer()),
        LvalueRef::<Const<T3>>::bind(__last.as_pointer()),
    )) {
        let __i = __v.borrow().len();
        __v.borrow_mut().push(ZeroInitialization::zero_init());
        ConstructibleFrom::construct(
            __v.as_pointer().decay().offset(__i),
            (LvalueRef::<Const<T4>>::bind(__it.borrow().iter_deref()),),
        );
        __it.borrow_mut().iter_inc();
    }
    Rc::try_unwrap(__v).ok().unwrap().into_inner()
}

fn f93<T1>(a0: Ptr<T1>) -> Ptr<T1> {
    a0
}

fn f95<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.begin()
}

fn f96<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.end()
}

fn f97<T1: ByteRepr>(a0: Ptr<Vec<T1>>, a1: Ptr<Vec<T1>>) {
    a0.swap_with(&a1, |__v| __v.with_mut(std::mem::take))
}

fn f98<T1>(a0: &Vec<T1>, a1: usize) -> &T1 {
    if a1 >= a0.len() {
        panic!("out of bounds access")
    }
    &a0[a1]
}

fn f99<T1>(a0: &Vec<T1>) -> &T1 {
    let __n = a0.len() - 1;
    &a0[__n]
}

fn f101<
    T1: ConstructibleFrom<(LvalueRef<Const<T4>>,)> + ZeroInitialization + ByteRepr,
    T2,
    T3: CppInputIterator<T4>,
    T4: ByteRepr,
>(
    a0: Ptr<Vec<T1>>,
    a1: RandomAccessIterator<T1>,
    a2: T3,
    a3: T3,
) -> RandomAccessIterator<T1> {
    let start_idx = a1.index();
    let temp_vec: Value<Vec<T1>> = Rc::new(RefCell::new(Vec::new()));
    let __it: Value<T3> = Rc::new(RefCell::new(a2));
    let __last: Value<T3> = Rc::new(RefCell::new(a3));
    while ConvertibleTo::<bool>::convert_value(<T3 as WeaklyEqualityComparableWith>::not_equal(
        LvalueRef::<Const<T3>>::bind(__it.as_pointer()),
        LvalueRef::<Const<T3>>::bind(__last.as_pointer()),
    )) {
        let __i = temp_vec.borrow().len();
        temp_vec.borrow_mut().push(ZeroInitialization::zero_init());
        ConstructibleFrom::construct(
            temp_vec.as_pointer().decay().offset(__i),
            (LvalueRef::<Const<T4>>::bind(__it.borrow().iter_deref()),),
        );
        __it.borrow_mut().iter_inc();
    }
    a0.with_mut(|v: &mut Vec<T1>| {
        v.splice(
            start_idx..start_idx,
            Rc::try_unwrap(temp_vec).ok().unwrap().into_inner(),
        );
    });
    a1
}

fn f103<'a, T1>(a0: &'a mut Vec<T1>, a1: Ptr<Vec<T1>>) -> &'a mut Vec<T1>
where
    Vec<T1>: MoveConstructible + ZeroInitialization,
{
    *a0 = move_constructed(&a1);
    a0
}

fn f104<T1>(a0: Ptr<T1>) -> RandomAccessIterator<T1> {
    a0.end()
}

fn f102<T1: CopyConstructible + ZeroInitialization>(a0: &mut Vec<T1>, a1: usize, a2: Ptr<T1>) {
    a0.resize_with(a1, || copy_constructed(a2.clone()))
}

fn f105<T1>(a0: &mut Vec<T1>, a1: Ptr<Vec<T1>>) -> &mut Vec<T1>
where
    Vec<T1>: CopyConstructible + ZeroInitialization,
{
    *a0 = copy_constructed(a1);
    a0
}

fn f110<T1>(a0: Ptr<Vec<T1>>) -> Vec<T1>
where
    Vec<T1>: CopyConstructible + ZeroInitialization,
{
    copy_constructed(a0)
}

fn f115<T1: CopyConstructible + ZeroInitialization + ByteRepr>(
    a0: &mut Vec<T1>,
    a1: RandomAccessIterator<T1>,
    a2: usize,
    a3: Ptr<T1>,
) -> RandomAccessIterator<T1> {
    let __off = a1.index();
    let __copies: Vec<T1> = (0..a2).map(|_| copy_constructed(a3.clone())).collect();
    a0.splice(__off..__off, __copies);
    a1
}

fn f116<T1: ByteRepr>(
    a0: &mut Vec<T1>,
    a1: RandomAccessIterator<T1>,
    a2: Vec<T1>,
) -> RandomAccessIterator<T1> {
    let __off = a1.index();
    a0.splice(__off..__off, a2);
    a1
}

fn f118<T1>(a0: Ptr<bool>, a1: usize) -> Ptr<bool> {
    a0.offset(a1 as isize)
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

fn f114<T1>(a0: &mut Vec<T1>, init: T1) -> &mut T1 {
    a0.push(init);
    let __n = a0.len() - 1;
    &mut a0[__n]
}

fn f108<T1>(a0: Ptr<Vec<T1>>) -> Vec<T1>
where
    Vec<T1>: MoveConstructible + ZeroInitialization,
{
    move_constructed(&a0)
}

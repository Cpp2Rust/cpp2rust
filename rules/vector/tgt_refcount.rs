// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::*;
use std::cell::RefCell;
use std::rc::Rc;

fn t5<
    T1: Cpp17Erasable<T2> + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + ZeroInitialization,
>() -> CxxVector<T1, T2> {
    CxxVector::zero_init()
}

fn t11<T1: ByteRepr>() -> CxxVector<T1> {
    CxxVector::zero_init()
}

fn t6<T1>() -> VectorBoolReference {
    VectorBoolReference::default()
}

fn t15<T1>() -> VectorBoolReference {
    VectorBoolReference::default()
}

// TODO: LvalueRef<T1>
fn t13<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

// TODO: LvalueRef<Const<T1>>
fn t14<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t9() -> usize {
    0_usize
}

fn t10<T1: ZeroInitialization>() -> T1 {
    ZeroInitialization::zero_init()
}

fn t17<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t18<T1: ByteRepr>() -> Ptr<T1> {
    Ptr::null()
}

fn t19() -> isize {
    0_isize
}

fn t20<T1, T2: ZeroInitialization>() -> T2 {
    ZeroInitialization::zero_init()
}

fn f38(ret: Ptr<CxxVector<bool, CxxAllocator<bool>>>, a0: usize, a1: LvalueRef<Const<bool>>) {
    Constructor::construct(ret, (a0, a1))
}

fn f40<T1: ByteRepr>(a0: Ptr<T1>) -> Ptr<T1> {
    a0.to_end()
}

fn f47(a0: LvalueRef<Const<VectorBoolReference>>) -> bool {
    VectorBoolReference::operator_bool(a0)
}

fn f60<
    T1: MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::erase(a0, a1)
}

fn f61<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> usize {
    CxxVector::size(a0)
}

fn f62<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> bool {
    CxxVector::empty(a0)
}

fn f63<T1: ByteRepr, T2: DefaultConstructible + ByteRepr>(ret: Ptr<CxxVector<T1, T2>>) {
    Constructor::construct(ret, ())
}

fn f64<
    T1: Cpp17Erasable<T2> + ZeroInitialization + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::pop_back(a0)
}

fn f65<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<CxxVector<T1, T2>>) -> Ptr<T1> {
    CxxVector::data(a0)
}

fn f66<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<CxxVector<T1, T2>>, a1: usize) -> LvalueRef<T1> {
    CxxVector::at(a0, a1)
}

fn f67<
    T1: Cpp17DefaultInsertable<T2>,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + DefaultConstructible,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: usize,
) {
    Constructor::construct(ret, (a0,))
}

fn f68<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<CxxVector<T1, T2>>) -> LvalueRef<T1> {
    CxxVector::front(a0)
}

fn f69<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<CxxVector<T1, T2>>) -> LvalueRef<T1> {
    CxxVector::back(a0)
}

fn f70<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> usize {
    CxxVector::capacity(a0)
}

fn f71<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
) {
    CxxVector::reserve(a0, a1)
}

fn f72<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<CxxVector<T1, T2>>) -> RandomAccessIterator<T1> {
    CxxVector::begin(a0)
}

fn f73<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RvalueRef<T1>,
) {
    CxxVector::push_back_rvalue(a0, a1)
}

fn f74<
    T1: Cpp17Erasable<T2> + Cpp17DefaultInsertable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
) {
    CxxVector::resize(a0, a1)
}

fn f75<
    T1: Cpp17Erasable<T2> + ZeroInitialization + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::clear(a0)
}

fn f76<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<CxxVector<T1, T2>>) -> RandomAccessIterator<T1> {
    CxxVector::end(a0)
}

fn f77<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + MoveAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: RvalueRef<T1>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert_rvalue(a0, a1, a2)
}

fn f78<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + DefaultConstructible,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: usize,
    a1: LvalueRef<Const<T1>>,
) {
    Constructor::construct(ret, (a0, a1))
}

fn f79<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + MoveAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: LvalueRef<Const<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert(a0, a1, a2)
}

fn f80<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<T1>>,
) {
    CxxVector::push_back(a0, a1)
}

fn f91<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + DefaultConstructible,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: ParameterObject<CxxInitializerList<T1>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f92<
    T1: Cpp17MoveInsertable<T2> + MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>
        + Cpp17AllocatorConstruct<T1, (<T3 as Indirection>::IndirectionResult,)>
        + DefaultConstructible,
    T3: CppInputIterator<T4> + IteratorTraits,
    T4: ByteRepr,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: ParameterObject<T3>,
    a1: ParameterObject<T3>,
) where
    T3::IteratorCategory: RangeInsertion<T1, T2, T3, T4>,
{
    Constructor::construct(ret.clone(), ());
    let __pos: Value<RandomAccessIterator<T1>> =
        Rc::new(RefCell::new(CxxVector::end(ret.clone().bind_lvalue())));
    CxxVector::insert_iterators(
        ret.clone().bind_lvalue(),
        ParameterObject::bind(__pos.as_pointer()),
        a0,
        a1,
    );
}

fn f93<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> Ptr<T1> {
    CxxVector::data_const(a0)
}

fn f95<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> RandomAccessIterator<T1> {
    CxxVector::begin_const(a0)
}

fn f96<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> RandomAccessIterator<T1> {
    CxxVector::end_const(a0)
}

fn f97<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<CxxVector<T1, T2>>,
) where
    CxxVector<T1, T2>: Swappable,
{
    Swappable::swap(a0, a1)
}

fn f98<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: usize,
) -> LvalueRef<Const<T1>> {
    CxxVector::at_const(a0, a1)
}

fn f99<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> LvalueRef<Const<T1>> {
    CxxVector::back_const(a0)
}

fn f101<
    T1: Cpp17MoveInsertable<T2> + MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>
        + Cpp17AllocatorConstruct<T1, (<T3 as Indirection>::IndirectionResult,)>,
    T3: CppInputIterator<T4> + IteratorTraits,
    T4: ByteRepr,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: ParameterObject<T3>,
    a3: ParameterObject<T3>,
) -> RandomAccessIterator<T1>
where
    T3::IteratorCategory: RangeInsertion<T1, T2, T3, T4>,
{
    CxxVector::insert_iterators(a0, a1, a2, a3)
}

fn f102<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
    a2: LvalueRef<Const<T1>>,
) {
    CxxVector::resize_value(a0, a1, a2)
}

fn f103<
    T1: Cpp17Erasable<T2> + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + Cpp17EqualityComparable,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RvalueRef<CxxVector<T1, T2>>,
) -> LvalueRef<CxxVector<T1, T2>>
where
    CxxVector<T1, T2>: MoveAssignable,
{
    MoveAssignable::move_assign(a0, a1)
}

fn f104<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> RandomAccessIterator<T1> {
    CxxVector::end_const(a0)
}

fn f105<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + Cpp17EqualityComparable,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> LvalueRef<CxxVector<T1, T2>>
where
    CxxVector<T1, T2>: CopyAssignable,
{
    CopyAssignable::copy_assign(a0, a1)
}

fn f106<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::shrink_to_fit(a0)
}

fn f108<T1: ByteRepr, T2: MoveConstructible>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: RvalueRef<CxxVector<T1, T2>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f110<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f114<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker>
        + Cpp17Erasable<T2>
        + Cpp17MoveInsertable<T2>
        + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
    T3,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: T3,
) -> LvalueRef<T1> {
    CxxVector::emplace_back(a0, a1)
}

fn f122<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker>
        + Cpp17Erasable<T2>
        + Cpp17MoveInsertable<T2>
        + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
    T3,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: T3,
) {
    CxxVector::emplace_back(a0, a1);
}

fn f115<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + MoveAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: usize,
    a3: LvalueRef<Const<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert_fill(a0, a1, a2, a3)
}

fn f116<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + MoveAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: ParameterObject<CxxInitializerList<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert_list(a0, a1, a2)
}

fn f117(ret: Ptr<VectorBoolReference>, a0: LvalueRef<Const<VectorBoolReference>>) {
    Constructor::construct(ret, (a0,))
}

fn f118<T1: ByteRepr>(
    ret: Ptr<VectorBoolReference>,
    a0: LvalueRef<CxxVector<bool, T1>>,
    a1: usize,
) {
    ret.write(VectorBoolReference::new(
        CxxVector::element(a0, a1).as_pointer(),
    ))
}

fn f119(a0: LvalueRef<VectorBoolReference>, a1: bool) -> LvalueRef<VectorBoolReference> {
    VectorBoolReference::assign(a0, a1)
}

fn f120(
    a0: LvalueRef<Const<VectorBoolReference>>,
    a1: bool,
) -> LvalueRef<Const<VectorBoolReference>> {
    VectorBoolReference::assign_const(a0, a1)
}

fn f121(
    a0: LvalueRef<VectorBoolReference>,
    a1: LvalueRef<Const<VectorBoolReference>>,
) -> LvalueRef<VectorBoolReference> {
    CopyAssignable::copy_assign(a0, a1)
}

fn f123<T1: ByteRepr, T2: ByteRepr>(a0: LvalueRef<CxxVector<T1, T2>>, a1: usize) -> LvalueRef<T1> {
    CxxVector::element(a0, a1)
}

fn f124<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: usize,
) -> LvalueRef<Const<T1>> {
    CxxVector::element_const(a0, a1)
}

fn f125<T1: ByteRepr>(a0: LvalueRef<Const<CxxVector<bool, T1>>>, a1: usize) -> bool {
    CxxVector::element_const(a0, a1).as_pointer().read()
}

fn f126<T1: Cpp17EqualityComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

fn f127<T1: Cpp17EqualityComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

fn f128<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

fn f129<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    GreaterThanComparable::is_greater(a0, a1)
}

fn f130<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    LessEqualComparable::is_less_equal(a0, a1)
}

fn f131<T1: LessThanComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    GreaterEqualComparable::is_greater_equal(a0, a1)
}

fn f132<T1: Cpp17EqualityComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    !Cpp17EqualityComparable::is_equal(a0, a1)
}

fn f133<T1: IsThreeWayComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lt(CxxVector::compare_three_way(a0, a1))
}

fn f134<T1: IsThreeWayComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gt(CxxVector::compare_three_way(a0, a1))
}

fn f135<T1: IsThreeWayComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lteq(CxxVector::compare_three_way(a0, a1))
}

fn f136<T1: IsThreeWayComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gteq(CxxVector::compare_three_way(a0, a1))
}

fn f137<T1: IsThreeWayComparable + ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> SynthThreeWayResult<T1>
where
    T1::Type: SynthThreeWay<T1>,
{
    CxxVector::compare_three_way(a0, a1)
}

fn f138<T1: ByteRepr, T2: CopyConstructible>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: LvalueRef<Const<T2>>,
) {
    Constructor::construct(ret, (a0,))
}

fn f139<
    T1: Cpp17DefaultInsertable<T2>,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: usize,
    a1: LvalueRef<Const<T2>>,
) {
    CxxVector::constructor_count_allocator(ret, a0, a1)
}

fn f140<
    T1: Cpp17CopyInsertable<T2>,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: usize,
    a1: LvalueRef<Const<T1>>,
    a2: LvalueRef<Const<T2>>,
) {
    Constructor::construct(ret, (a0, a1, a2))
}

fn f141<
    T1: Cpp17CopyInsertable<T2>,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<T2>>,
) {
    Constructor::construct(ret, (a0, a1))
}

fn f142<T1: ByteRepr, T2: ByteRepr + Cpp17EqualityComparable>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: RvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<T2>>,
) where
    CxxVector<T1, T2>: Constructor<(RvalueRef<CxxVector<T1, T2>>, LvalueRef<Const<T2>>)>,
{
    Constructor::construct(ret, (a0, a1))
}

fn f143<
    T1: Cpp17CopyInsertable<T2>,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: ParameterObject<CxxInitializerList<T1>>,
    a1: LvalueRef<Const<T2>>,
) {
    Constructor::construct(ret, (a0, a1))
}

fn f144<
    T1: Cpp17MoveInsertable<T2> + MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>
        + Cpp17AllocatorConstruct<T1, (<T3 as Indirection>::IndirectionResult,)>
        + CopyConstructible,
    T3: CppInputIterator<T4> + IteratorTraits,
    T4: ByteRepr,
>(
    ret: Ptr<CxxVector<T1, T2>>,
    a0: ParameterObject<T3>,
    a1: ParameterObject<T3>,
    a2: LvalueRef<Const<T2>>,
) where
    T3::IteratorCategory: RangeInsertion<T1, T2, T3, T4>,
{
    Constructor::construct(ret.clone(), (a2,));
    let __pos: Value<RandomAccessIterator<T1>> =
        Rc::new(RefCell::new(CxxVector::end(ret.clone().bind_lvalue())));
    CxxVector::insert_iterators(
        ret.clone().bind_lvalue(),
        ParameterObject::bind(__pos.as_pointer()),
        a0,
        a1,
    );
}

fn f145<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> RandomAccessIterator<T1> {
    CxxVector::begin_const(a0)
}

fn f146<T1: ByteRepr, T2: ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> LvalueRef<Const<T1>> {
    CxxVector::front_const(a0)
}

fn f147<T1: ByteRepr, T2: AllocatorTraits<SizeType = usize>>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> usize {
    CxxVector::max_size(a0)
}

fn f148<T1: ByteRepr, T2: CopyConstructible + ByteRepr>(
    ret: Ptr<T2>,
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) {
    Constructor::construct(ret, (CxxVector::get_allocator(a0),))
}

fn f149<
    T1: MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: ParameterObject<RandomAccessIterator<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::erase_range(a0, a1, a2)
}

fn f150<
    T1: MoveAssignable + Cpp17Erasable<T2> + Cpp17EqualityComparable<T3> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
    T3: ByteRepr,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<T3>>,
) -> usize {
    CxxVector::erase_value(a0, a1)
}

fn f151<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + CopyAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
    a2: LvalueRef<Const<T1>>,
) {
    CxxVector::assign_fill(a0, a1, a2)
}

fn f152<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + CopyAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<CxxInitializerList<T1>>,
) {
    CxxVector::assign_list(a0, a1)
}

fn f153<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + CopyAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<CxxInitializerList<T1>>,
) -> LvalueRef<CxxVector<T1, T2>> {
    let __this = a0.as_pointer();
    CxxVector::assign_list(LvalueRef::bind(__this.clone()), a1);
    __this.bind_lvalue()
}

fn f154<
    T1: Cpp17Erasable<T2> + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + Destructible,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    Destructible::destroy(a0)
}

fn f155<
    T1: Cpp17EmplaceConstructible<T2, T3, OrphanRuleMarker>
        + Cpp17Erasable<T2>
        + Cpp17MoveInsertable<T2>
        + MoveAssignable
        + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
    T3,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: T3,
) -> RandomAccessIterator<T1> {
    CxxVector::emplace(a0, a1, a2)
}

fn f156<
    T1: MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
    T3,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<T3>,
) -> usize
where
    T3: Predicate<LvalueRef<T1>>,
{
    CxxVector::erase_if(a0, a1)
}

fn f157<
    T1: AssignableFrom<<T3 as Indirection>::IndirectionResult>
        + Cpp17Erasable<T2>
        + ZeroInitialization
        + ByteRepr,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>
        + Cpp17AllocatorConstruct<T1, (<T3 as Indirection>::IndirectionResult,)>,
    T3: CppInputIterator<T4> + IteratorTraits,
    T4: ByteRepr,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<T3>,
    a2: ParameterObject<T3>,
) where
    T3::IteratorCategory: RangeAssignment<T1, T2, T3, T4>,
{
    CxxVector::assign_iterators(a0, a1, a2)
}

fn f158<T1: ByteRepr>(
    ret: Ptr<VectorBoolIterator<VectorBoolReference>>,
    a0: LvalueRef<CxxVector<bool, T1>>,
) {
    ret.write(VectorBoolIterator::from_vector_iterator(CxxVector::begin(
        a0,
    )))
}

fn f159<T1: ByteRepr>(
    ret: Ptr<VectorBoolIterator<bool>>,
    a0: LvalueRef<Const<CxxVector<bool, T1>>>,
) {
    ret.write(VectorBoolIterator::from_vector_iterator(
        CxxVector::begin_const(a0),
    ))
}

fn f160<T1: ByteRepr>(
    ret: Ptr<VectorBoolIterator<VectorBoolReference>>,
    a0: LvalueRef<CxxVector<bool, T1>>,
) {
    ret.write(VectorBoolIterator::from_vector_iterator(CxxVector::end(a0)))
}

fn f161<T1: ByteRepr>(
    ret: Ptr<VectorBoolIterator<bool>>,
    a0: LvalueRef<Const<CxxVector<bool, T1>>>,
) {
    ret.write(VectorBoolIterator::from_vector_iterator(
        CxxVector::end_const(a0),
    ))
}

fn f162<T1: ByteRepr>(
    ret: Ptr<VectorBoolIterator<bool>>,
    a0: LvalueRef<Const<CxxVector<bool, T1>>>,
) {
    ret.write(VectorBoolIterator::from_vector_iterator(
        CxxVector::begin_const(a0),
    ))
}

fn f163<T1: ByteRepr>(
    ret: Ptr<VectorBoolIterator<bool>>,
    a0: LvalueRef<Const<CxxVector<bool, T1>>>,
) {
    ret.write(VectorBoolIterator::from_vector_iterator(
        CxxVector::end_const(a0),
    ))
}

fn f164(a0: LvalueRef<VectorBoolReference>) {
    VectorBoolReference::flip(a0)
}

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::OrphanRuleMarker;
use libcc2rs::unsafe_model::*;

unsafe fn t5<
    T1: Cpp17Erasable<T2>,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + ZeroInitialization,
>() -> CxxVector<T1, T2> {
    ZeroInitialization::zero_init()
}

fn t9() -> usize {
    0_usize
}

fn t10<T1>() -> T1 {
    unimplemented!()
}

unsafe fn t11<T1>() -> CxxVector<T1> {
    ZeroInitialization::zero_init()
}

fn t6<T1>() -> VectorBoolReference {
    VectorBoolReference::default()
}

// TODO: LvalueRef<T1>
fn t13<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t15<T1>() -> VectorBoolReference {
    VectorBoolReference::default()
}

fn t16<T1>() -> bool {
    false
}

// TODO: LvalueRef<Const<T1>>
fn t14<T1>() -> *const T1 {
    ::std::ptr::null()
}

fn t17<T1>() -> *mut T1 {
    ::std::ptr::null_mut()
}

fn t18<T1>() -> *const T1 {
    ::std::ptr::null()
}

fn t19() -> isize {
    0_isize
}

unsafe fn t20<T1, T2: ZeroInitialization>() -> T2 {
    ZeroInitialization::zero_init()
}

unsafe fn f38(
    ret: *mut CxxVector<bool, CxxAllocator<bool>>,
    a0: usize,
    a1: LvalueRef<Const<bool>>,
) {
    Constructor::construct(ret, (a0, a1))
}

unsafe fn f40<T1>(a0: Vec<T1>) -> *const T1 {
    a0.as_ptr().add(a0.len())
}

unsafe fn f47(a0: LvalueRef<Const<VectorBoolReference>>) -> bool {
    VectorBoolReference::operator_bool(a0)
}

unsafe fn f60<
    T1: MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::erase(a0, a1)
}

unsafe fn f61<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> usize {
    CxxVector::size(a0)
}

unsafe fn f62<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> bool {
    CxxVector::empty(a0)
}

unsafe fn f63<T1, T2: DefaultConstructible>(ret: *mut CxxVector<T1, T2>) {
    Constructor::construct(ret, ())
}

unsafe fn f64<
    T1: Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::pop_back(a0)
}

unsafe fn f65<T1, T2>(a0: LvalueRef<CxxVector<T1, T2>>) -> *mut T1 {
    CxxVector::data(a0)
}

unsafe fn f66<T1, T2>(a0: LvalueRef<CxxVector<T1, T2>>, a1: usize) -> LvalueRef<T1> {
    CxxVector::at(a0, a1)
}

unsafe fn f67<
    T1: Cpp17DefaultInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + DefaultConstructible,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: usize,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f68<T1, T2>(a0: LvalueRef<CxxVector<T1, T2>>) -> LvalueRef<T1> {
    CxxVector::front(a0)
}

unsafe fn f69<T1, T2>(a0: LvalueRef<CxxVector<T1, T2>>) -> LvalueRef<T1> {
    CxxVector::back(a0)
}

unsafe fn f70<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> usize {
    CxxVector::capacity(a0)
}

unsafe fn f71<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
) {
    CxxVector::reserve(a0, a1)
}

unsafe fn f72<T1, T2>(a0: LvalueRef<CxxVector<T1, T2>>) -> RandomAccessIterator<T1> {
    CxxVector::begin(a0)
}

unsafe fn f73<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: RvalueRef<T1>,
) {
    CxxVector::push_back_rvalue(a0, a1)
}

unsafe fn f74<
    T1: Cpp17Erasable<T2> + Cpp17DefaultInsertable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
) {
    CxxVector::resize(a0, a1)
}

unsafe fn f75<
    T1: Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::clear(a0)
}

unsafe fn f76<T1, T2>(a0: LvalueRef<CxxVector<T1, T2>>) -> RandomAccessIterator<T1> {
    CxxVector::end(a0)
}

unsafe fn f77<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + MoveAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: RvalueRef<T1>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert_rvalue(a0, a1, a2)
}

unsafe fn f78<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + DefaultConstructible,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: usize,
    a1: LvalueRef<Const<T1>>,
) {
    Constructor::construct(ret, (a0, a1))
}

unsafe fn f79<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + MoveAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: LvalueRef<Const<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert(a0, a1, a2)
}

unsafe fn f80<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<T1>>,
) {
    CxxVector::push_back(a0, a1)
}

unsafe fn f91<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + DefaultConstructible,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: ParameterObject<CxxInitializerList<T1>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f92<
    T1: Cpp17MoveInsertable<T2> + MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>
        + Cpp17AllocatorConstruct<T1, (<T3 as Indirection>::IndirectionResult,)>
        + DefaultConstructible,
    T3: CppInputIterator<T4> + IteratorTraits,
    T4: ZeroInitialization,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: ParameterObject<T3>,
    a1: ParameterObject<T3>,
) where
    T3::IteratorCategory: RangeInsertion<T1, T2, T3, T4>,
{
    Constructor::construct(ret, ());
    let mut __pos = CxxVector::<T1, T2>::end(ret.bind_lvalue());
    CxxVector::<T1, T2>::insert_iterators(
        ret.bind_lvalue(),
        ParameterObject::bind(&raw mut __pos),
        a0,
        a1,
    );
}

unsafe fn f93<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> *const T1 {
    CxxVector::data_const(a0)
}

unsafe fn f95<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> RandomAccessIterator<T1> {
    CxxVector::begin_const(a0)
}

unsafe fn f96<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> RandomAccessIterator<T1> {
    CxxVector::end_const(a0)
}

unsafe fn f97<T1, T2>(a0: LvalueRef<CxxVector<T1, T2>>, a1: LvalueRef<CxxVector<T1, T2>>)
where
    CxxVector<T1, T2>: Swappable,
{
    Swappable::swap(a0, a1)
}

unsafe fn f98<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>, a1: usize) -> LvalueRef<Const<T1>> {
    CxxVector::at_const(a0, a1)
}

unsafe fn f99<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> LvalueRef<Const<T1>> {
    CxxVector::back_const(a0)
}

unsafe fn f101<
    T1: Cpp17MoveInsertable<T2> + MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>
        + Cpp17AllocatorConstruct<T1, (<T3 as Indirection>::IndirectionResult,)>,
    T3: CppInputIterator<T4> + IteratorTraits,
    T4: ZeroInitialization,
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

unsafe fn f102<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
    a2: LvalueRef<Const<T1>>,
) {
    CxxVector::resize_value(a0, a1, a2)
}

unsafe fn f103<
    T1: Cpp17Erasable<T2> + ZeroInitialization,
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

unsafe fn f104<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> RandomAccessIterator<T1> {
    CxxVector::end_const(a0)
}

unsafe fn f105<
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

unsafe fn f106<
    T1: Cpp17Erasable<T2> + Cpp17MoveInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    CxxVector::shrink_to_fit(a0)
}

unsafe fn f108<T1, T2: MoveConstructible>(
    ret: *mut CxxVector<T1, T2>,
    a0: RvalueRef<CxxVector<T1, T2>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f110<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f114<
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

unsafe fn f122<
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

unsafe fn f115<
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

unsafe fn f116<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + MoveAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: ParameterObject<CxxInitializerList<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::insert_list(a0, a1, a2)
}

unsafe fn f117(ret: *mut VectorBoolReference, a0: LvalueRef<Const<VectorBoolReference>>) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f118<T1>(ret: *mut VectorBoolReference, a0: LvalueRef<CxxVector<bool, T1>>, a1: usize) {
    ret.write(VectorBoolReference::new(
        CxxVector::element(a0, a1).as_ptr(),
    ))
}

unsafe fn f119(a0: LvalueRef<VectorBoolReference>, a1: bool) -> LvalueRef<VectorBoolReference> {
    VectorBoolReference::assign(a0, a1)
}

unsafe fn f120(
    a0: LvalueRef<Const<VectorBoolReference>>,
    a1: bool,
) -> LvalueRef<Const<VectorBoolReference>> {
    VectorBoolReference::assign_const(a0, a1)
}

unsafe fn f121(
    a0: LvalueRef<VectorBoolReference>,
    a1: LvalueRef<Const<VectorBoolReference>>,
) -> LvalueRef<VectorBoolReference> {
    CopyAssignable::copy_assign(a0, a1)
}

unsafe fn f123<T1, T2>(a0: LvalueRef<CxxVector<T1, T2>>, a1: usize) -> LvalueRef<T1> {
    CxxVector::element(a0, a1)
}

unsafe fn f124<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>, a1: usize) -> LvalueRef<Const<T1>> {
    CxxVector::element_const(a0, a1)
}

unsafe fn f125<T1>(a0: LvalueRef<Const<CxxVector<bool, T1>>>, a1: usize) -> bool {
    *CxxVector::element_const(a0, a1).as_const_ptr()
}

unsafe fn f126<T1: Cpp17EqualityComparable, T2: ZeroInitialization + ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    Cpp17EqualityComparable::is_equal(a0, a1)
}

unsafe fn f127<T1: Cpp17EqualityComparable, T2: ZeroInitialization + ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    NotEqualComparable::is_not_equal(a0, a1)
}

unsafe fn f128<T1: LessThanComparable, T2: ZeroInitialization + ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    LessThanComparable::is_less(a0, a1)
}

unsafe fn f129<T1: LessThanComparable, T2: ZeroInitialization + ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    GreaterThanComparable::is_greater(a0, a1)
}

unsafe fn f130<T1: LessThanComparable, T2: ZeroInitialization + ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    LessEqualComparable::is_less_equal(a0, a1)
}

unsafe fn f131<T1: LessThanComparable, T2: ZeroInitialization + ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    GreaterEqualComparable::is_greater_equal(a0, a1)
}

unsafe fn f132<T1: Cpp17EqualityComparable, T2: ZeroInitialization + ByteRepr>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool {
    !Cpp17EqualityComparable::is_equal(a0, a1)
}

unsafe fn f133<T1: IsThreeWayComparable, T2>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lt(CxxVector::compare_three_way(a0, a1))
}

unsafe fn f134<T1: IsThreeWayComparable, T2>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gt(CxxVector::compare_three_way(a0, a1))
}

unsafe fn f135<T1: IsThreeWayComparable, T2>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_lteq(CxxVector::compare_three_way(a0, a1))
}

unsafe fn f136<T1: IsThreeWayComparable, T2>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> bool
where
    T1::Type: SynthThreeWay<T1>,
{
    is_gteq(CxxVector::compare_three_way(a0, a1))
}

unsafe fn f137<T1: IsThreeWayComparable, T2>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> SynthThreeWayResult<T1>
where
    T1::Type: SynthThreeWay<T1>,
{
    CxxVector::compare_three_way(a0, a1)
}

unsafe fn f138<T1, T2: CopyConstructible>(ret: *mut CxxVector<T1, T2>, a0: LvalueRef<Const<T2>>) {
    Constructor::construct(ret, (a0,))
}

unsafe fn f139<
    T1: Cpp17DefaultInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: usize,
    a1: LvalueRef<Const<T2>>,
) {
    CxxVector::<T1, T2>::constructor_count_allocator(ret, a0, a1)
}

unsafe fn f140<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: usize,
    a1: LvalueRef<Const<T1>>,
    a2: LvalueRef<Const<T2>>,
) {
    Constructor::construct(ret, (a0, a1, a2))
}

unsafe fn f141<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
    a1: LvalueRef<Const<T2>>,
) {
    Constructor::construct(ret, (a0, a1))
}

unsafe fn f142<T1, T2: ZeroInitialization + Cpp17EqualityComparable>(
    ret: *mut CxxVector<T1, T2>,
    a0: RvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<T2>>,
) where
    CxxVector<T1, T2>: Constructor<(RvalueRef<CxxVector<T1, T2>>, LvalueRef<Const<T2>>)>,
{
    Constructor::construct(ret, (a0, a1))
}

unsafe fn f143<
    T1: Cpp17CopyInsertable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + CopyConstructible,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: ParameterObject<CxxInitializerList<T1>>,
    a1: LvalueRef<Const<T2>>,
) {
    Constructor::construct(ret, (a0, a1))
}

unsafe fn f144<
    T1: Cpp17MoveInsertable<T2> + MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>
        + Cpp17AllocatorConstruct<T1, (<T3 as Indirection>::IndirectionResult,)>
        + CopyConstructible,
    T3: CppInputIterator<T4> + IteratorTraits,
    T4: ZeroInitialization,
>(
    ret: *mut CxxVector<T1, T2>,
    a0: ParameterObject<T3>,
    a1: ParameterObject<T3>,
    a2: LvalueRef<Const<T2>>,
) where
    T3::IteratorCategory: RangeInsertion<T1, T2, T3, T4>,
{
    Constructor::construct(ret, (a2,));
    let mut __pos = CxxVector::<T1, T2>::end(ret.bind_lvalue());
    CxxVector::<T1, T2>::insert_iterators(
        ret.bind_lvalue(),
        ParameterObject::bind(&raw mut __pos),
        a0,
        a1,
    );
}

unsafe fn f145<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> RandomAccessIterator<T1> {
    CxxVector::begin_const(a0)
}

unsafe fn f146<T1, T2>(a0: LvalueRef<Const<CxxVector<T1, T2>>>) -> LvalueRef<Const<T1>> {
    CxxVector::front_const(a0)
}

unsafe fn f147<T1, T2: AllocatorTraits<SizeType = usize>>(
    a0: LvalueRef<Const<CxxVector<T1, T2>>>,
) -> usize {
    CxxVector::max_size(a0)
}

unsafe fn f148<T1, T2: CopyConstructible>(ret: *mut T2, a0: LvalueRef<Const<CxxVector<T1, T2>>>) {
    Constructor::construct(ret, (CxxVector::get_allocator(a0),))
}

unsafe fn f149<
    T1: MoveAssignable + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<RandomAccessIterator<T1>>,
    a2: ParameterObject<RandomAccessIterator<T1>>,
) -> RandomAccessIterator<T1> {
    CxxVector::erase_range(a0, a1, a2)
}

unsafe fn f150<
    T1: MoveAssignable + Cpp17Erasable<T2> + Cpp17EqualityComparable<T3> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
    T3: ByteRepr,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: LvalueRef<Const<T3>>,
) -> usize {
    CxxVector::erase_value(a0, a1)
}

unsafe fn f151<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + CopyAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: usize,
    a2: LvalueRef<Const<T1>>,
) {
    CxxVector::assign_fill(a0, a1, a2)
}

unsafe fn f152<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + CopyAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<CxxInitializerList<T1>>,
) {
    CxxVector::assign_list(a0, a1)
}

unsafe fn f153<
    T1: Cpp17Erasable<T2> + Cpp17CopyInsertable<T2> + CopyAssignable + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<CxxInitializerList<T1>>,
) -> LvalueRef<CxxVector<T1, T2>> {
    let __this = a0.as_ptr();
    CxxVector::assign_list(LvalueRef::<CxxVector<T1, T2>>::bind(__this), a1);
    __this.bind_lvalue()
}

unsafe fn f154<
    T1: Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize> + Destructible,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
) {
    Destructible::destroy(a0)
}

unsafe fn f155<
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

unsafe fn f156<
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

unsafe fn f157<
    T1: AssignableFrom<<T3 as Indirection>::IndirectionResult> + Cpp17Erasable<T2> + ZeroInitialization,
    T2: AllocatorTraits<ValueType = T1, SizeType = usize>
        + Cpp17AllocatorConstruct<T1, (<T3 as Indirection>::IndirectionResult,)>,
    T3: CppInputIterator<T4> + IteratorTraits,
    T4: ZeroInitialization,
>(
    a0: LvalueRef<CxxVector<T1, T2>>,
    a1: ParameterObject<T3>,
    a2: ParameterObject<T3>,
) where
    T3::IteratorCategory: RangeAssignment<T1, T2, T3, T4>,
{
    CxxVector::assign_iterators(a0, a1, a2)
}

unsafe fn f158<T1>(
    ret: *mut VectorBoolIterator<VectorBoolReference>,
    a0: LvalueRef<CxxVector<bool, T1>>,
) {
    ret.write(VectorBoolIterator::from_vector_iterator(CxxVector::begin(
        a0,
    )))
}

unsafe fn f159<T1>(ret: *mut VectorBoolIterator<bool>, a0: LvalueRef<Const<CxxVector<bool, T1>>>) {
    ret.write(VectorBoolIterator::from_vector_iterator(
        CxxVector::begin_const(a0),
    ))
}

unsafe fn f160<T1>(
    ret: *mut VectorBoolIterator<VectorBoolReference>,
    a0: LvalueRef<CxxVector<bool, T1>>,
) {
    ret.write(VectorBoolIterator::from_vector_iterator(CxxVector::end(a0)))
}

unsafe fn f161<T1>(ret: *mut VectorBoolIterator<bool>, a0: LvalueRef<Const<CxxVector<bool, T1>>>) {
    ret.write(VectorBoolIterator::from_vector_iterator(
        CxxVector::end_const(a0),
    ))
}

unsafe fn f162<T1>(ret: *mut VectorBoolIterator<bool>, a0: LvalueRef<Const<CxxVector<bool, T1>>>) {
    ret.write(VectorBoolIterator::from_vector_iterator(
        CxxVector::begin_const(a0),
    ))
}

unsafe fn f163<T1>(ret: *mut VectorBoolIterator<bool>, a0: LvalueRef<Const<CxxVector<bool, T1>>>) {
    ret.write(VectorBoolIterator::from_vector_iterator(
        CxxVector::end_const(a0),
    ))
}

unsafe fn f164(a0: LvalueRef<VectorBoolReference>) {
    VectorBoolReference::flip(a0)
}

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::marker::PhantomData;
use std::mem::MaybeUninit;

use crate::{
    ArgRepr, AsPointer, BindTo, BindToUnsafe, ByteRepr, Const, Constructor, ConstructorUnsafe,
    CopyAssignable, CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe,
    Cpp17CopyInsertable, Cpp17CopyInsertableUnsafe, Cpp17EqualityComparable,
    Cpp17EqualityComparableUnsafe, Cpp17Erasable, Cpp17ErasableUnsafe, Cpp17MoveInsertable,
    Cpp17MoveInsertableUnsafe, CppInputIterator, CppInputIteratorUnsafe, CppRange,
    CxxInitializerList, CxxInitializerListUnsafe, Destructible, DestructibleUnsafe, FnPtrArg,
    ForwardIteratorCategory, Indirection, IndirectionUnsafe, InputIteratorTag,
    IsThreeWayComparable, IteratorTraits, LessThanComparable, LessThanComparableUnsafe, LvalueRef,
    LvalueRefUnsafe, MoveAssignable, MoveAssignableUnsafe, MoveIfNoexceptType,
    MoveIfNoexceptTypeUnsafe, NotEqualComparable, NotEqualComparableUnsafe, ParameterObject,
    ParameterObjectUnsafe, PrefixIncrement, PrefixIncrementUnsafe, Ptr, RandomAccessIterator,
    RandomAccessIteratorUnsafe, RvalueRef, RvalueRefUnsafe, StrongOrdering, Swappable,
    SwappableUnsafe, SynthThreeWay, SynthThreeWayResult, SynthThreeWayResultUnsafe,
    SynthThreeWayUnsafe, ThreeWayComparable, ThreeWayComparableUnsafe, ValueInitialization,
    ValueInitializationUnsafe, ZeroInitialization, ZeroInitializationUnsafe,
    copy_constructed_unsafe, is_neq, move_if_noexcept, move_if_noexcept_unsafe, record_from_repr,
    synth_three_way, synth_three_way_unsafe,
};

// std::allocator<T> in the refcount model.
pub struct CxxStdAllocator<T>(PhantomData<T>);

impl<T> ZeroInitialization for CxxStdAllocator<T> {
    fn zero_init() -> Self {
        Self(PhantomData)
    }
}

// std::vector<T, A> in the refcount model. The elements are in an array of
// `cap` objects, of which the first `len` are alive and the others are zero
// initialized. The allocator is not called yet.
pub struct CxxVector<T, A = CxxStdAllocator<T>> {
    start: Ptr<T>,
    len: usize,
    cap: usize,
    alloc: PhantomData<A>,
}

impl<T: 'static, A: 'static> CxxVector<T, A> {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        this.as_pointer().with(|v| v.len)
    }

    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        this.as_pointer().with(|v| v.cap)
    }

    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        this.as_pointer().with(|v| v.len == 0)
    }

    pub fn data(this: LvalueRef<Self>) -> Ptr<T> {
        this.as_pointer().with(|v| v.start.clone())
    }

    pub fn data_const(this: LvalueRef<Const<Self>>) -> Ptr<T> {
        this.as_pointer().with(|v| v.start.clone())
    }

    pub fn element(this: LvalueRef<Self>, n: usize) -> Ptr<T> {
        this.as_pointer().with(|v| v.start.offset(n))
    }

    pub fn element_const(this: LvalueRef<Const<Self>>, n: usize) -> Ptr<T> {
        this.as_pointer().with(|v| v.start.offset(n))
    }

    pub fn at(this: LvalueRef<Self>, n: usize) -> Ptr<T> {
        this.as_pointer()
            .with(|v| checked_element(&v.start, v.len, n))
    }

    pub fn at_const(this: LvalueRef<Const<Self>>, n: usize) -> Ptr<T> {
        this.as_pointer()
            .with(|v| checked_element(&v.start, v.len, n))
    }

    pub fn front(this: LvalueRef<Self>) -> Ptr<T> {
        this.as_pointer().with(|v| v.start.clone())
    }

    pub fn front_const(this: LvalueRef<Const<Self>>) -> Ptr<T> {
        this.as_pointer().with(|v| v.start.clone())
    }

    pub fn back(this: LvalueRef<Self>) -> Ptr<T> {
        this.as_pointer().with(|v| v.start.offset(v.len - 1))
    }

    pub fn back_const(this: LvalueRef<Const<Self>>) -> Ptr<T> {
        this.as_pointer().with(|v| v.start.offset(v.len - 1))
    }

    pub fn begin(this: LvalueRef<Self>) -> RandomAccessIterator<T> {
        RandomAccessIterator::Vec(this.as_pointer().with(|v| v.start.clone()))
    }

    pub fn begin_const(this: LvalueRef<Const<Self>>) -> RandomAccessIterator<T> {
        RandomAccessIterator::Vec(this.as_pointer().with(|v| v.start.clone()))
    }

    pub fn end(this: LvalueRef<Self>) -> RandomAccessIterator<T> {
        RandomAccessIterator::Vec(this.as_pointer().with(|v| v.start.offset(v.len)))
    }

    pub fn end_const(this: LvalueRef<Const<Self>>) -> RandomAccessIterator<T> {
        RandomAccessIterator::Vec(this.as_pointer().with(|v| v.start.offset(v.len)))
    }
}

impl<T: Cpp17Erasable<A> + ZeroInitialization + ByteRepr, A: 'static> CxxVector<T, A> {
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let (start, len) = Self::live(LvalueRef::bind(this.clone()));
        for i in 0..len {
            destroy_at(start.offset(i));
        }
        Self::set_len(LvalueRef::bind(this.clone()), 0);
    }

    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let (start, len) = Self::live(LvalueRef::bind(this.clone()));
        destroy_at(start.offset(len - 1));
        Self::set_len(LvalueRef::bind(this.clone()), len - 1);
    }

    pub fn reserve(this: LvalueRef<Self>, n: usize)
    where
        T: Cpp17MoveInsertable<A>,
    {
        let this = this.as_pointer();
        if n > Self::capacity(LvalueRef::bind(this.clone())) {
            Self::reallocate(LvalueRef::bind(this.clone()), n);
        }
    }

    pub fn shrink_to_fit(this: LvalueRef<Self>)
    where
        T: Cpp17MoveInsertable<A>,
    {
        let this = this.as_pointer();
        let (_, len, cap) = Self::raw(LvalueRef::bind(this.clone()));
        if cap > len {
            Self::reallocate(LvalueRef::bind(this.clone()), len);
        }
    }

    pub fn resize(this: LvalueRef<Self>, n: usize)
    where
        T: ValueInitialization + Cpp17MoveInsertable<A>,
    {
        let this = this.as_pointer();
        let (_, len, cap) = Self::raw(LvalueRef::bind(this.clone()));
        if n <= len {
            Self::truncate(LvalueRef::bind(this.clone()), n);
            return;
        }
        if n > cap {
            Self::reallocate(LvalueRef::bind(this.clone()), grown_capacity(len, n - len));
        }
        let start = Self::data(LvalueRef::bind(this.clone()));
        for i in len..n {
            T::value_init(start.offset(i));
        }
        Self::set_len(LvalueRef::bind(this.clone()), n);
    }

    pub fn resize_value(this: LvalueRef<Self>, n: usize, value: LvalueRef<Const<T>>)
    where
        T: Cpp17CopyInsertable<A>,
    {
        let this = this.as_pointer();
        let len = Self::size(LvalueRef::bind(this.clone()));
        if n <= len {
            Self::truncate(LvalueRef::bind(this.clone()), n);
            return;
        }
        Self::append_with(LvalueRef::bind(this.clone()), n - len, |dst| {
            T::copy_constructor(dst, LvalueRef::bind(value.as_pointer()))
        });
    }

    pub fn push_back(this: LvalueRef<Self>, value: LvalueRef<Const<T>>)
    where
        T: Cpp17CopyInsertable<A>,
    {
        Self::emplace_back(this, (value,));
    }

    pub fn push_back_rvalue(this: LvalueRef<Self>, value: RvalueRef<T>)
    where
        T: Cpp17MoveInsertable<A>,
    {
        Self::emplace_back(this, (value,));
    }

    pub fn emplace_back<Args>(this: LvalueRef<Self>, args: Args) -> Ptr<T>
    where
        T: Constructor<Args> + Cpp17MoveInsertable<A>,
    {
        let this = this.as_pointer();
        let (start, len, cap) = Self::raw(LvalueRef::bind(this.clone()));
        if len < cap {
            T::constructor(start.offset(len), args);
            Self::set_len(LvalueRef::bind(this.clone()), len + 1);
            return start.offset(len);
        }
        // The new element is constructed before the others are moved, since
        // args may refer to them.
        let new_cap = grown_capacity(len, 1);
        let new_start = allocate::<T>(new_cap);
        T::constructor(new_start.offset(len), args);
        relocate::<T, A>(start.clone(), new_start.clone(), len);
        free(start);
        Self::set(
            LvalueRef::bind(this.clone()),
            new_start.clone(),
            len + 1,
            new_cap,
        );
        new_start.offset(len)
    }

    pub fn insert(
        this: LvalueRef<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        value: LvalueRef<Const<T>>,
    ) -> RandomAccessIterator<T>
    where
        T: Cpp17CopyInsertable<A> + MoveAssignable,
    {
        Self::insert_one(this, pos, value)
    }

    pub fn insert_rvalue(
        this: LvalueRef<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        value: RvalueRef<T>,
    ) -> RandomAccessIterator<T>
    where
        T: MoveAssignable + Cpp17MoveInsertable<A>,
    {
        Self::insert_one(this, pos, value)
    }

    // Inserts the elements of [first, last), each constructed by construct
    // from the element that the iterator points to.
    pub fn insert_iterators<I: CppInputIterator<U> + IteratorTraits, U: ByteRepr>(
        this: LvalueRef<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
        construct: impl FnMut(Ptr<T>, Ptr<U>),
    ) -> RandomAccessIterator<T>
    where
        I::IteratorCategory: RangeInsertion<T, A, I, U>,
    {
        let this = this.as_pointer();
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        <I::IteratorCategory as RangeInsertion<T, A, I, U>>::insert(
            LvalueRef::bind(this.clone()),
            p,
            first,
            last,
            construct,
        );
        RandomAccessIterator::Vec(Self::element(LvalueRef::bind(this), p))
    }

    pub fn insert_fill(
        this: LvalueRef<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        n: usize,
        value: LvalueRef<Const<T>>,
    ) -> RandomAccessIterator<T>
    where
        T: Cpp17CopyInsertable<A> + MoveAssignable,
    {
        let this = this.as_pointer();
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        Self::insert_with(LvalueRef::bind(this.clone()), p, n, |dst| {
            T::copy_constructor(dst, LvalueRef::bind(value.as_pointer()))
        });
        RandomAccessIterator::Vec(Self::element(LvalueRef::bind(this), p))
    }

    pub fn insert_list(
        this: LvalueRef<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        list: ParameterObject<CxxInitializerList<T>>,
    ) -> RandomAccessIterator<T>
    where
        T: Cpp17CopyInsertable<A> + MoveAssignable,
    {
        let this = this.as_pointer();
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        let list = list.as_pointer();
        let (from, n) = (
            CxxInitializerList::begin(LvalueRef::bind(list.clone())),
            CxxInitializerList::size(LvalueRef::bind(list)),
        );
        let mut k = 0;
        Self::insert_with(LvalueRef::bind(this.clone()), p, n, |dst| {
            T::copy_constructor(dst, LvalueRef::bind(from.offset(k)));
            k += 1;
        });
        RandomAccessIterator::Vec(Self::element(LvalueRef::bind(this), p))
    }

    pub fn erase(
        this: LvalueRef<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
    ) -> RandomAccessIterator<T>
    where
        T: MoveAssignable,
    {
        let this = this.as_pointer();
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        let (start, len) = Self::live(LvalueRef::bind(this.clone()));
        for i in p + 1..len {
            T::move_assign(start.offset(i - 1), RvalueRef::bind(start.offset(i)));
        }
        destroy_at(start.offset(len - 1));
        Self::set_len(LvalueRef::bind(this.clone()), len - 1);
        RandomAccessIterator::Vec(start.offset(p))
    }
}

impl<T: 'static, A: 'static> ByteRepr for CxxVector<T, A> {}

impl<T, A> crate::IsNothrowMoveConstructible for CxxVector<T, A> {
    type Type = crate::TrueType;
}

impl<T, A> crate::IsCopyConstructible for CxxVector<T, A> {
    type Type = crate::TrueType;
}

impl<T, A> crate::IsThreeWayComparable for CxxVector<T, A> {
    type Type = crate::TrueType;
}

impl<T> crate::IsNothrowMoveConstructible for CxxStdAllocator<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for CxxStdAllocator<T> {
    type Type = crate::TrueType;
}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T: CopyConstructible + ZeroInitialization, A: 'static> Clone for CxxVector<T, A> {
    fn clone(&self) -> Self {
        let start = allocate::<T>(self.len);
        for i in 0..self.len {
            T::copy_constructor(start.offset(i), LvalueRef::bind(self.start.offset(i)));
        }
        Self {
            start,
            len: self.len,
            cap: self.len,
            alloc: PhantomData,
        }
    }
}

impl<T, A> ZeroInitialization for CxxVector<T, A> {
    fn zero_init() -> Self {
        Self {
            start: Ptr::null(),
            len: 0,
            cap: 0,
            alloc: PhantomData,
        }
    }
}

impl<T: Cpp17Erasable<A> + 'static, A: 'static> Destructible for CxxVector<T, A> {
    fn destroy(this: Ptr<Self>) {
        let (start, len, _) = Self::take(LvalueRef::bind(this.clone()));
        destroy_range(start.clone(), len);
        free(start);
    }
}

impl<T: 'static, A: 'static> Constructor<()> for CxxVector<T, A> {
    fn constructor(this: Ptr<Self>, _: ()) {
        Self::set(LvalueRef::bind(this.clone()), Ptr::null(), 0, 0);
    }
}

impl<T: ValueInitialization + 'static, A: 'static> Constructor<(usize,)> for CxxVector<T, A> {
    fn constructor(this: Ptr<Self>, (n,): (usize,)) {
        let start = allocate::<T>(n);
        for i in 0..n {
            T::value_init(start.offset(i));
        }
        Self::set(LvalueRef::bind(this.clone()), start, n, n);
    }
}

impl<T: CopyConstructible + ZeroInitialization, A: 'static>
    Constructor<(usize, LvalueRef<Const<T>>)> for CxxVector<T, A>
{
    fn constructor(this: Ptr<Self>, (n, value): (usize, LvalueRef<Const<T>>)) {
        let start = allocate::<T>(n);
        for i in 0..n {
            T::copy_constructor(start.offset(i), LvalueRef::bind(value.as_pointer()));
        }
        Self::set(LvalueRef::bind(this.clone()), start, n, n);
    }
}

impl<T: CopyConstructible + ZeroInitialization, A: 'static>
    Constructor<(ParameterObject<CxxInitializerList<T>>,)> for CxxVector<T, A>
{
    fn constructor(this: Ptr<Self>, (list,): (ParameterObject<CxxInitializerList<T>>,)) {
        let list = list.as_pointer();
        let (from, n) = (
            CxxInitializerList::begin(LvalueRef::bind(list.clone())),
            CxxInitializerList::size(LvalueRef::bind(list)),
        );
        let start = allocate::<T>(n);
        for i in 0..n {
            T::copy_constructor(start.offset(i), LvalueRef::bind(from.offset(i)));
        }
        Self::set(LvalueRef::bind(this.clone()), start, n, n);
    }
}

impl<T: CopyConstructible + ZeroInitialization, A: 'static> Constructor<(LvalueRef<Const<Self>>,)>
    for CxxVector<T, A>
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        let (start, len) = Self::copied(src);
        Self::set(LvalueRef::bind(this.clone()), start, len, len);
    }
}

impl<T: 'static, A: 'static> Constructor<(RvalueRef<Self>,)> for CxxVector<T, A> {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Self>,)) {
        let (start, len, cap) = Self::take(LvalueRef::bind(src.as_pointer()));
        Self::set(LvalueRef::bind(this.clone()), start, len, cap);
    }
}

impl<T: Cpp17Erasable<A> + 'static, A: 'static> MoveAssignable for CxxVector<T, A> {
    fn move_assign(this: Ptr<Self>, src: RvalueRef<Self>) -> Ptr<Self> {
        let (start, len, cap) = Self::take(LvalueRef::bind(src.as_pointer()));
        let (old, old_len, _) = Self::take(LvalueRef::bind(this.clone()));
        destroy_range(old.clone(), old_len);
        free(old);
        Self::set(LvalueRef::bind(this.clone()), start, len, cap);
        this
    }
}

impl<T: CopyConstructible + Cpp17Erasable<A> + ZeroInitialization, A: 'static> CopyAssignable
    for CxxVector<T, A>
{
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        let (start, len) = Self::copied(src);
        let (old, old_len, _) = Self::take(LvalueRef::bind(this.clone()));
        destroy_range(old.clone(), old_len);
        free(old);
        Self::set(LvalueRef::bind(this.clone()), start, len, len);
        this
    }
}

impl<T: 'static, A: 'static> Swappable for CxxVector<T, A> {
    fn swap(this: LvalueRef<Self>, other: LvalueRef<Self>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let (a, a_len, a_cap) = Self::take(LvalueRef::bind(this.clone()));
        let (b, b_len, b_cap) = Self::take(LvalueRef::bind(other.clone()));
        Self::set(LvalueRef::bind(this.clone()), b, b_len, b_cap);
        Self::set(LvalueRef::bind(other.clone()), a, a_len, a_cap);
    }
}

crate::operators!(
    <T: Cpp17EqualityComparable + 'static, A: 'static> CxxVector<T, A>,
    is_equal = |a, b| {
        let (x, m) = Self::live(LvalueRef::bind(a));
        let (y, n) = Self::live(LvalueRef::bind(b));
        m == n
            && (0..m)
                .all(|i| T::is_equal(LvalueRef::bind(x.offset(i)), LvalueRef::bind(y.offset(i))))
    },
    is_not_equal = |a, b| !Self::is_equal(LvalueRef::bind(a), LvalueRef::bind(b)),
);

crate::operators!(
    <T: LessThanComparable + 'static, A: 'static> CxxVector<T, A>,
    is_less = |a, b| {
        let (x, m) = Self::live(LvalueRef::bind(a));
        let (y, n) = Self::live(LvalueRef::bind(b));
        for i in 0..m.min(n) {
            if T::is_less(LvalueRef::bind(x.offset(i)), LvalueRef::bind(y.offset(i))) {
                return true;
            }
            if T::is_less(LvalueRef::bind(y.offset(i)), LvalueRef::bind(x.offset(i))) {
                return false;
            }
        }
        m < n
    },
    is_greater = |a, b| Self::is_less(LvalueRef::bind(b), LvalueRef::bind(a)),
    is_less_equal = |a, b| !Self::is_less(LvalueRef::bind(b), LvalueRef::bind(a)),
    is_greater_equal = |a, b| !Self::is_less(LvalueRef::bind(a), LvalueRef::bind(b)),
);

impl<T: IsThreeWayComparable + ByteRepr + 'static, A: 'static> CxxVector<T, A>
where
    T::Type: SynthThreeWay<T>,
{
    // [container.opt.reqmts]/4: a <=> b is lexicographical_compare_three_way
    // over the elements with synth-three-way.
    pub fn compare_three_way(
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) -> SynthThreeWayResult<T> {
        let (x, m) = Self::live(a);
        let (y, n) = Self::live(b);
        for i in 0..m.min(n) {
            let order =
                synth_three_way::<T>(LvalueRef::bind(x.offset(i)), LvalueRef::bind(y.offset(i)));
            if is_neq(order) {
                return order;
            }
        }
        StrongOrdering::from(m.cmp(&n)).into()
    }
}

impl<T, A: 'static> ThreeWayComparable for CxxVector<T, A>
where
    T: Cpp17EqualityComparable + LessThanComparable + IsThreeWayComparable + 'static,
    T::Type: SynthThreeWay<T>,
{
    type Category = SynthThreeWayResult<T>;

    fn three_way(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) -> Self::Category {
        Self::compare_three_way(a, b)
    }
}

impl<T: 'static, A: 'static> FnPtrArg for CxxVector<T, A> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

impl<T: 'static, A: 'static> CxxVector<T, A> {
    fn live(this: LvalueRef<Const<Self>>) -> (Ptr<T>, usize) {
        let this = this.as_pointer();
        this.with(|v| (v.start.clone(), v.len))
    }

    fn raw(this: LvalueRef<Const<Self>>) -> (Ptr<T>, usize, usize) {
        let this = this.as_pointer();
        this.with(|v| (v.start.clone(), v.len, v.cap))
    }

    fn set(this: LvalueRef<Self>, start: Ptr<T>, len: usize, cap: usize) {
        let this = this.as_pointer();
        this.with_mut(|v| {
            v.start = start;
            v.len = len;
            v.cap = cap;
        })
    }

    fn set_len(this: LvalueRef<Self>, len: usize) {
        let this = this.as_pointer();
        this.with_mut(|v| v.len = len)
    }

    // The storage of the vector that this points to, which is left empty.
    fn take(this: LvalueRef<Self>) -> (Ptr<T>, usize, usize) {
        let this = this.as_pointer();
        this.with_mut(|v| {
            let raw = (std::mem::replace(&mut v.start, Ptr::null()), v.len, v.cap);
            v.len = 0;
            v.cap = 0;
            raw
        })
    }
}

impl<T: CopyConstructible + ZeroInitialization, A: 'static> CxxVector<T, A> {
    fn copied(src: LvalueRef<Const<Self>>) -> (Ptr<T>, usize) {
        let src = src.as_pointer();
        let (from, len) = Self::live(LvalueRef::bind(src));
        let start = allocate::<T>(len);
        for i in 0..len {
            T::copy_constructor(start.offset(i), LvalueRef::bind(from.offset(i)));
        }
        (start, len)
    }
}

impl<T: Cpp17Erasable<A> + ZeroInitialization + ByteRepr, A: 'static> CxxVector<T, A> {
    fn truncate(this: LvalueRef<Self>, n: usize) {
        let this = this.as_pointer();
        let (start, len) = Self::live(LvalueRef::bind(this.clone()));
        for i in n..len {
            destroy_at(start.offset(i));
        }
        Self::set_len(LvalueRef::bind(this.clone()), n);
    }

    fn reallocate(this: LvalueRef<Self>, new_cap: usize)
    where
        T: Cpp17MoveInsertable<A>,
    {
        let this = this.as_pointer();
        let (start, len, _) = Self::raw(LvalueRef::bind(this.clone()));
        let new_start = allocate::<T>(new_cap);
        relocate::<T, A>(start.clone(), new_start.clone(), len);
        free(start);
        Self::set(LvalueRef::bind(this.clone()), new_start, len, new_cap);
    }

    fn insert_one<R>(
        this: LvalueRef<Self>,
        pos: ParameterObject<RandomAccessIterator<T>>,
        value: R,
    ) -> RandomAccessIterator<T>
    where
        T: Constructor<(R,)> + MoveAssignable + Cpp17MoveInsertable<A>,
    {
        let this = this.as_pointer();
        let p = pos.as_pointer().with(RandomAccessIterator::index);
        let mut value = Some(value);
        Self::insert_with(LvalueRef::bind(this.clone()), p, 1, |dst| {
            T::constructor(dst, (value.take().unwrap(),))
        });
        RandomAccessIterator::Vec(Self::element(LvalueRef::bind(this), p))
    }

    // [vector.capacity]/18: appends sz - size() copies of c to the sequence.
    fn append_with(this: LvalueRef<Self>, n: usize, mut construct: impl FnMut(Ptr<T>))
    where
        T: Cpp17MoveInsertable<A>,
    {
        let this = this.as_pointer();
        let (start, len, cap) = Self::raw(LvalueRef::bind(this.clone()));
        if len + n <= cap {
            for k in 0..n {
                construct(start.offset(len + k));
            }
            Self::set_len(LvalueRef::bind(this), len + n);
        } else {
            let new_cap = grown_capacity(len, n);
            let new_start = allocate::<T>(new_cap);
            for k in 0..n {
                construct(new_start.offset(len + k));
            }
            relocate::<T, A>(start.clone(), new_start.clone(), len);
            free(start);
            Self::set(LvalueRef::bind(this), new_start, len + n, new_cap);
        }
    }

    // [sequence.reqmts]/34: inserts n copies of t before p.
    fn insert_with(this: LvalueRef<Self>, pos: usize, n: usize, mut construct: impl FnMut(Ptr<T>))
    where
        T: MoveAssignable + Cpp17MoveInsertable<A>,
    {
        let this = this.as_pointer();
        if n == 0 {
            return;
        }
        let (start, len, cap) = Self::raw(LvalueRef::bind(this.clone()));
        if pos == len {
            Self::append_with(LvalueRef::bind(this), n, construct);
            return;
        }
        let tmp = allocate::<T>(n);
        for k in 0..n {
            construct(tmp.offset(k));
        }
        if len + n > cap {
            let new_cap = grown_capacity(len, n);
            let new_start = allocate::<T>(new_cap);
            relocate::<T, A>(start.clone(), new_start.clone(), pos);
            relocate::<T, A>(tmp.clone(), new_start.offset(pos), n);
            relocate::<T, A>(start.offset(pos), new_start.offset(pos + n), len - pos);
            free(start);
            Self::set(LvalueRef::bind(this.clone()), new_start, len + n, new_cap);
        } else {
            for i in (pos..len).rev() {
                let (src, dst) = (start.offset(i), start.offset(i + n));
                if i + n >= len {
                    T::move_constructor(dst, RvalueRef::bind(src));
                } else {
                    T::move_assign(dst, RvalueRef::bind(src));
                }
            }
            for k in 0..n {
                let (src, dst) = (tmp.offset(k), start.offset(pos + k));
                if pos + k < len {
                    T::move_assign(dst, RvalueRef::bind(src));
                } else {
                    T::move_constructor(dst, RvalueRef::bind(src));
                }
            }
            destroy_range(tmp.clone(), n);
            Self::set_len(LvalueRef::bind(this.clone()), len + n);
        }
        free(tmp);
    }
}

// std::allocator<T> in the unsafe model.
pub struct CxxStdAllocatorUnsafe<T>(PhantomData<T>);

impl<T> ZeroInitializationUnsafe for CxxStdAllocatorUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self(PhantomData)
    }
}

// std::vector<T, A> in the unsafe model. The elements are in an allocation of
// `cap` objects, of which the first `len` are alive and the others are
// uninitialized. The allocator is not called yet.
pub struct CxxVectorUnsafe<T, A = CxxStdAllocatorUnsafe<T>> {
    start: *mut T,
    len: usize,
    cap: usize,
    alloc: PhantomData<A>,
}

impl<T, A> CxxVectorUnsafe<T, A> {
    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn size(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        let this = this.as_const_ptr();
        unsafe { (*this).len }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn capacity(this: LvalueRefUnsafe<Const<Self>>) -> usize {
        let this = this.as_const_ptr();
        unsafe { (*this).cap }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn empty(this: LvalueRefUnsafe<Const<Self>>) -> bool {
        let this = this.as_const_ptr();
        unsafe { (*this).len == 0 }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn data(this: LvalueRefUnsafe<Self>) -> *mut T {
        let this = this.as_ptr();
        unsafe { (*this).start }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn data_const(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        let this = this.as_const_ptr();
        unsafe { (*this).start.cast_const() }
    }

    /// # Safety
    /// `this` points to a live vector with more than `n` elements.
    pub unsafe fn element(this: LvalueRefUnsafe<Self>, n: usize) -> *mut T {
        let this = this.as_ptr();
        unsafe { (*this).start.add(n) }
    }

    /// # Safety
    /// `this` points to a live vector with more than `n` elements.
    pub unsafe fn element_const(this: LvalueRefUnsafe<Const<Self>>, n: usize) -> *const T {
        let this = this.as_const_ptr();
        unsafe { (*this).start.add(n).cast_const() }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn at(this: LvalueRefUnsafe<Self>, n: usize) -> *mut T {
        let this = this.as_ptr();
        unsafe { checked_element_unsafe((*this).start, (*this).len, n) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn at_const(this: LvalueRefUnsafe<Const<Self>>, n: usize) -> *const T {
        let this = this.as_const_ptr();
        unsafe { checked_element_unsafe((*this).start, (*this).len, n).cast_const() }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn front(this: LvalueRefUnsafe<Self>) -> *mut T {
        let this = this.as_ptr();
        unsafe { (*this).start }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn front_const(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        let this = this.as_const_ptr();
        unsafe { (*this).start.cast_const() }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn back(this: LvalueRefUnsafe<Self>) -> *mut T {
        let this = this.as_ptr();
        unsafe { (*this).start.add((*this).len - 1) }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn back_const(this: LvalueRefUnsafe<Const<Self>>) -> *const T {
        let this = this.as_const_ptr();
        unsafe { (*this).start.add((*this).len - 1).cast_const() }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn begin(this: LvalueRefUnsafe<Self>) -> RandomAccessIteratorUnsafe<T> {
        let this = this.as_ptr();
        unsafe { RandomAccessIteratorUnsafe::Vec((*this).start) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn begin_const(this: LvalueRefUnsafe<Const<Self>>) -> RandomAccessIteratorUnsafe<T> {
        let this = this.as_const_ptr();
        unsafe { RandomAccessIteratorUnsafe::Vec((*this).start) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn end(this: LvalueRefUnsafe<Self>) -> RandomAccessIteratorUnsafe<T> {
        let this = this.as_ptr();
        unsafe { RandomAccessIteratorUnsafe::Vec((*this).start.wrapping_add((*this).len)) }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn end_const(this: LvalueRefUnsafe<Const<Self>>) -> RandomAccessIteratorUnsafe<T> {
        let this = this.as_const_ptr();
        unsafe { RandomAccessIteratorUnsafe::Vec((*this).start.wrapping_add((*this).len)) }
    }
}

impl<T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe, A> CxxVectorUnsafe<T, A> {
    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn clear(this: LvalueRefUnsafe<Self>) {
        let this = this.as_ptr();
        unsafe {
            destroy_range_unsafe((*this).start, (*this).len);
            (*this).len = 0;
        }
    }

    /// # Safety
    /// `this` points to a live, nonempty vector.
    pub unsafe fn pop_back(this: LvalueRefUnsafe<Self>) {
        let this = this.as_ptr();
        unsafe {
            (*this).len -= 1;
            destroy_at_unsafe((*this).start.add((*this).len));
        }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn reserve(this: LvalueRefUnsafe<Self>, n: usize)
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            if n > (*this).cap {
                Self::reallocate(LvalueRefUnsafe::bind(this), n);
            }
        }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn shrink_to_fit(this: LvalueRefUnsafe<Self>)
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            if (*this).cap > (*this).len {
                Self::reallocate(LvalueRefUnsafe::bind(this), (*this).len);
            }
        }
    }

    /// # Safety
    /// `this` points to a live vector.
    pub unsafe fn resize(this: LvalueRefUnsafe<Self>, n: usize)
    where
        T: ValueInitializationUnsafe + Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let len = (*this).len;
            if n <= len {
                Self::truncate(LvalueRefUnsafe::bind(this), n);
                return;
            }
            if n > (*this).cap {
                Self::reallocate(LvalueRefUnsafe::bind(this), grown_capacity(len, n - len));
            }
            for i in len..n {
                T::value_init((*this).start.add(i));
            }
            (*this).len = n;
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `value` refers to a live object.
    pub unsafe fn resize_value(
        this: LvalueRefUnsafe<Self>,
        n: usize,
        value: LvalueRefUnsafe<Const<T>>,
    ) where
        T: Cpp17CopyInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let len = (*this).len;
            if n <= len {
                Self::truncate(LvalueRefUnsafe::bind(this), n);
                return;
            }
            Self::append_with(LvalueRefUnsafe::bind(this), n - len, |dst| {
                T::copy_constructor(dst, LvalueRefUnsafe::bind(value.as_const_ptr()))
            });
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `value` refers to a live object.
    pub unsafe fn push_back(this: LvalueRefUnsafe<Self>, value: LvalueRefUnsafe<Const<T>>)
    where
        T: Cpp17CopyInsertableUnsafe<A>,
    {
        unsafe {
            Self::emplace_back(this, (value,));
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `value` to a live object.
    pub unsafe fn push_back_rvalue(this: LvalueRefUnsafe<Self>, value: RvalueRefUnsafe<T>)
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        unsafe {
            Self::emplace_back(this, (value,));
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `args` refer to live objects.
    pub unsafe fn emplace_back<Args>(this: LvalueRefUnsafe<Self>, args: Args) -> *mut T
    where
        T: ConstructorUnsafe<Args> + Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            if len < cap {
                prepare_unsafe(start.add(len));
                T::constructor(start.add(len), args);
                (*this).len = len + 1;
                return start.add(len);
            }
            // The new element is constructed before the others are moved,
            // since args may refer to them.
            let new_cap = grown_capacity(len, 1);
            let new_start = allocate_unsafe::<T>(new_cap);
            prepare_unsafe(new_start.add(len));
            T::constructor(new_start.add(len), args);
            relocate_unsafe::<T, A>(start, new_start, len);
            free_unsafe(start, cap);
            Self::set(LvalueRefUnsafe::bind(this), new_start, len + 1, new_cap);
            new_start.add(len)
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `value` refers to a
    /// live object.
    pub unsafe fn insert(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        value: LvalueRefUnsafe<Const<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: Cpp17CopyInsertableUnsafe<A> + MoveAssignableUnsafe,
    {
        unsafe { Self::insert_one(this, pos, value) }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `value` to a live
    /// object.
    pub unsafe fn insert_rvalue(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        value: RvalueRefUnsafe<T>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: MoveAssignableUnsafe + Cpp17MoveInsertableUnsafe<A>,
    {
        unsafe { Self::insert_one(this, pos, value) }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `[first, last)` is
    /// a range of live objects outside of it.
    pub unsafe fn insert_iterators<I: CppInputIteratorUnsafe<U> + IteratorTraits, U>(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
        construct: impl FnMut(*mut T, *const U),
    ) -> RandomAccessIteratorUnsafe<T>
    where
        I::IteratorCategory: RangeInsertionUnsafe<T, A, I, U>,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            <I::IteratorCategory as RangeInsertionUnsafe<T, A, I, U>>::insert(
                LvalueRefUnsafe::bind(this),
                p,
                first,
                last,
                construct,
            );
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `value` refers to a
    /// live object.
    pub unsafe fn insert_fill(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        n: usize,
        value: LvalueRefUnsafe<Const<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: Cpp17CopyInsertableUnsafe<A> + MoveAssignableUnsafe,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            Self::insert_with(LvalueRefUnsafe::bind(this), p, n, |dst| {
                T::copy_constructor(dst, LvalueRefUnsafe::bind(value.as_const_ptr()))
            });
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    /// # Safety
    /// `this` points to a live vector, `pos` into it, and `list` to a live
    /// list.
    pub unsafe fn insert_list(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        list: ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: Cpp17CopyInsertableUnsafe<A> + MoveAssignableUnsafe,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            let list = list.as_ptr();
            let (from, n) = (
                CxxInitializerListUnsafe::<T>::begin(LvalueRefUnsafe::bind(list)),
                CxxInitializerListUnsafe::<T>::size(LvalueRefUnsafe::bind(list)),
            );
            let mut k = 0;
            Self::insert_with(LvalueRefUnsafe::bind(this), p, n, |dst| {
                T::copy_constructor(dst, LvalueRefUnsafe::bind(from.add(k)));
                k += 1;
            });
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    /// # Safety
    /// `this` points to a live vector, and `pos` to one of its elements.
    pub unsafe fn erase(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: MoveAssignableUnsafe,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            let (start, len) = ((*this).start, (*this).len);
            for i in p + 1..len {
                T::move_assign(start.add(i - 1), RvalueRefUnsafe::bind(start.add(i)));
            }
            destroy_at_unsafe(start.add(len - 1));
            (*this).len = len - 1;
            RandomAccessIteratorUnsafe::Vec(start.add(p))
        }
    }
}

impl<T, A> ZeroInitializationUnsafe for CxxVectorUnsafe<T, A> {
    unsafe fn zero_init() -> Self {
        Self {
            start: std::ptr::null_mut(),
            len: 0,
            cap: 0,
            alloc: PhantomData,
        }
    }
}

impl<T: 'static, A: 'static> ByteRepr for CxxVectorUnsafe<T, A> {}

impl<T, A> crate::IsNothrowMoveConstructible for CxxVectorUnsafe<T, A> {
    type Type = crate::TrueType;
}

impl<T, A> crate::IsCopyConstructible for CxxVectorUnsafe<T, A> {
    type Type = crate::TrueType;
}

impl<T, A> crate::IsThreeWayComparable for CxxVectorUnsafe<T, A> {
    type Type = crate::TrueType;
}

impl<T> crate::IsNothrowMoveConstructible for CxxStdAllocatorUnsafe<T> {
    type Type = crate::TrueType;
}

impl<T> crate::IsCopyConstructible for CxxStdAllocatorUnsafe<T> {
    type Type = crate::TrueType;
}

// TODO: remove, once records and copies of library objects use
// CopyConstructible instead of Clone.
impl<T: CopyConstructibleUnsafe + ZeroInitializationUnsafe, A> Clone for CxxVectorUnsafe<T, A> {
    fn clone(&self) -> Self {
        unsafe {
            let start = allocate_unsafe::<T>(self.len);
            for i in 0..self.len {
                prepare_unsafe(start.add(i));
                T::copy_constructor(start.add(i), LvalueRefUnsafe::bind(self.start.add(i)));
            }
            Self {
                start,
                len: self.len,
                cap: self.len,
                alloc: PhantomData,
            }
        }
    }
}

impl<T: Cpp17ErasableUnsafe<A>, A> DestructibleUnsafe for CxxVectorUnsafe<T, A> {
    unsafe fn destroy(this: *mut Self) {
        unsafe {
            let (start, len, cap) = Self::take(LvalueRefUnsafe::bind(this));
            destroy_range_unsafe(start, len);
            free_unsafe(start, cap);
        }
    }
}

impl<T, A> ConstructorUnsafe<()> for CxxVectorUnsafe<T, A> {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { Self::set(LvalueRefUnsafe::bind(this), std::ptr::null_mut(), 0, 0) }
    }
}

impl<T: ValueInitializationUnsafe, A> ConstructorUnsafe<(usize,)> for CxxVectorUnsafe<T, A> {
    unsafe fn constructor(this: *mut Self, (n,): (usize,)) {
        unsafe {
            let start = allocate_unsafe::<T>(n);
            for i in 0..n {
                T::value_init(start.add(i));
            }
            Self::set(LvalueRefUnsafe::bind(this), start, n, n);
        }
    }
}

impl<T: CopyConstructibleUnsafe + ZeroInitializationUnsafe, A>
    ConstructorUnsafe<(usize, LvalueRefUnsafe<Const<T>>)> for CxxVectorUnsafe<T, A>
{
    unsafe fn constructor(this: *mut Self, (n, value): (usize, LvalueRefUnsafe<Const<T>>)) {
        unsafe {
            let start = allocate_unsafe::<T>(n);
            for i in 0..n {
                prepare_unsafe(start.add(i));
                T::copy_constructor(start.add(i), LvalueRefUnsafe::bind(value.as_const_ptr()));
            }
            Self::set(LvalueRefUnsafe::bind(this), start, n, n);
        }
    }
}

impl<T: CopyConstructibleUnsafe + ZeroInitializationUnsafe, A>
    ConstructorUnsafe<(ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,)>
    for CxxVectorUnsafe<T, A>
{
    unsafe fn constructor(
        this: *mut Self,
        (list,): (ParameterObjectUnsafe<CxxInitializerListUnsafe<T>>,),
    ) {
        unsafe {
            let list = list.as_ptr();
            let (from, n) = (
                CxxInitializerListUnsafe::<T>::begin(LvalueRefUnsafe::bind(list)),
                CxxInitializerListUnsafe::<T>::size(LvalueRefUnsafe::bind(list)),
            );
            let start = allocate_unsafe::<T>(n);
            for i in 0..n {
                prepare_unsafe(start.add(i));
                T::copy_constructor(start.add(i), LvalueRefUnsafe::bind(from.add(i)));
            }
            Self::set(LvalueRefUnsafe::bind(this), start, n, n);
        }
    }
}

impl<T: CopyConstructibleUnsafe + ZeroInitializationUnsafe, A>
    ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for CxxVectorUnsafe<T, A>
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        unsafe {
            let (start, len) = Self::copied(src);
            Self::set(LvalueRefUnsafe::bind(this), start, len, len);
        }
    }
}

impl<T, A> ConstructorUnsafe<(RvalueRefUnsafe<Self>,)> for CxxVectorUnsafe<T, A> {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<Self>,)) {
        unsafe {
            let (start, len, cap) = Self::take(LvalueRefUnsafe::bind(src.as_ptr()));
            Self::set(LvalueRefUnsafe::bind(this), start, len, cap);
        }
    }
}

impl<T: Cpp17ErasableUnsafe<A>, A> MoveAssignableUnsafe for CxxVectorUnsafe<T, A> {
    unsafe fn move_assign(this: *mut Self, src: RvalueRefUnsafe<Self>) -> *mut Self {
        unsafe {
            let (start, len, cap) = Self::take(LvalueRefUnsafe::bind(src.as_ptr()));
            let (old, old_len, old_cap) = Self::take(LvalueRefUnsafe::bind(this));
            destroy_range_unsafe(old, old_len);
            free_unsafe(old, old_cap);
            Self::set(LvalueRefUnsafe::bind(this), start, len, cap);
            this
        }
    }
}

impl<T: CopyConstructibleUnsafe + Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe, A>
    CopyAssignableUnsafe for CxxVectorUnsafe<T, A>
{
    unsafe fn copy_assign(this: *mut Self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        unsafe {
            let (start, len) = Self::copied(src);
            let (old, old_len, old_cap) = Self::take(LvalueRefUnsafe::bind(this));
            destroy_range_unsafe(old, old_len);
            free_unsafe(old, old_cap);
            Self::set(LvalueRefUnsafe::bind(this), start, len, len);
            this
        }
    }
}

impl<T, A> SwappableUnsafe for CxxVectorUnsafe<T, A> {
    unsafe fn swap(this: LvalueRefUnsafe<Self>, other: LvalueRefUnsafe<Self>) {
        unsafe {
            let this = this.as_ptr();
            let other = other.as_ptr();
            let (a, a_len, a_cap) = Self::take(LvalueRefUnsafe::bind(this));
            let (b, b_len, b_cap) = Self::take(LvalueRefUnsafe::bind(other));
            Self::set(LvalueRefUnsafe::bind(this), b, b_len, b_cap);
            Self::set(LvalueRefUnsafe::bind(other), a, a_len, a_cap);
        }
    }
}

crate::operators_unsafe!(
    <T: Cpp17EqualityComparableUnsafe, A> CxxVectorUnsafe<T, A>,
    is_equal = |a, b| unsafe {
        let (x, m, y, n) = ((*a).start, (*a).len, (*b).start, (*b).len);
        m == n
            && (0..m).all(|i| {
                T::is_equal(
                    LvalueRefUnsafe::bind(x.add(i)),
                    LvalueRefUnsafe::bind(y.add(i)),
                )
            })
    },
    is_not_equal = |a, b| unsafe {
        !Self::is_equal(LvalueRefUnsafe::bind(a.cast_mut()), LvalueRefUnsafe::bind(b.cast_mut()))
    },
);

crate::operators_unsafe!(
    <T: LessThanComparableUnsafe, A> CxxVectorUnsafe<T, A>,
    is_less = |a, b| unsafe {
        let (x, m, y, n) = ((*a).start, (*a).len, (*b).start, (*b).len);
        for i in 0..m.min(n) {
            if T::is_less(
                LvalueRefUnsafe::bind(x.add(i)),
                LvalueRefUnsafe::bind(y.add(i)),
            ) {
                return true;
            }
            if T::is_less(
                LvalueRefUnsafe::bind(y.add(i)),
                LvalueRefUnsafe::bind(x.add(i)),
            ) {
                return false;
            }
        }
        m < n
    },
    is_greater = |a, b| unsafe {
        Self::is_less(LvalueRefUnsafe::bind(b), LvalueRefUnsafe::bind(a))
    },
    is_less_equal = |a, b| unsafe {
        !Self::is_less(LvalueRefUnsafe::bind(b), LvalueRefUnsafe::bind(a))
    },
    is_greater_equal = |a, b| unsafe {
        !Self::is_less(LvalueRefUnsafe::bind(a), LvalueRefUnsafe::bind(b))
    },
);

impl<T: IsThreeWayComparable, A> CxxVectorUnsafe<T, A>
where
    T::Type: SynthThreeWayUnsafe<T>,
{
    /// # Safety
    /// `a` and `b` must refer to live vectors.
    pub unsafe fn compare_three_way(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> SynthThreeWayResultUnsafe<T> {
        unsafe {
            let (a, b) = (a.as_const_ptr(), b.as_const_ptr());
            let (x, m, y, n) = ((*a).start, (*a).len, (*b).start, (*b).len);
            for i in 0..m.min(n) {
                let order = synth_three_way_unsafe::<T>(
                    LvalueRefUnsafe::bind(x.add(i)),
                    LvalueRefUnsafe::bind(y.add(i)),
                );
                if is_neq(order) {
                    return order;
                }
            }
            StrongOrdering::from(m.cmp(&n)).into()
        }
    }
}

impl<T, A> ThreeWayComparableUnsafe for CxxVectorUnsafe<T, A>
where
    T: Cpp17EqualityComparableUnsafe + LessThanComparableUnsafe + IsThreeWayComparable,
    T::Type: SynthThreeWayUnsafe<T>,
{
    type Category = SynthThreeWayResultUnsafe<T>;

    unsafe fn three_way(
        a: LvalueRefUnsafe<Const<Self>>,
        b: LvalueRefUnsafe<Const<Self>>,
    ) -> Self::Category {
        unsafe { Self::compare_three_way(a, b) }
    }
}

impl<T, A> CppRange for CxxVectorUnsafe<T, A> {
    type Iter = RandomAccessIteratorUnsafe<T>;
    fn begin(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.start)
    }
    fn end(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.start.wrapping_add(self.len))
    }
}

impl<T: 'static, A: 'static> FnPtrArg for CxxVectorUnsafe<T, A> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

impl<T, A> CxxVectorUnsafe<T, A> {
    unsafe fn set(this: LvalueRefUnsafe<Self>, start: *mut T, len: usize, cap: usize) {
        let this = this.as_ptr();
        unsafe {
            (*this).start = start;
            (*this).len = len;
            (*this).cap = cap;
        }
    }

    // The storage of the vector that this points to, which is left empty.
    unsafe fn take(this: LvalueRefUnsafe<Self>) -> (*mut T, usize, usize) {
        let this = this.as_ptr();
        unsafe {
            let raw = ((*this).start, (*this).len, (*this).cap);
            Self::set(LvalueRefUnsafe::bind(this), std::ptr::null_mut(), 0, 0);
            raw
        }
    }

    unsafe fn position(
        this: LvalueRefUnsafe<Const<Self>>,
        pos: &RandomAccessIteratorUnsafe<T>,
    ) -> usize {
        let this = this.as_const_ptr();
        let RandomAccessIteratorUnsafe::Vec(p) = pos;
        let start = unsafe { (*this).start };
        p.addr().wrapping_sub(start.addr()) / std::mem::size_of::<T>().max(1)
    }
}

impl<T: CopyConstructibleUnsafe + ZeroInitializationUnsafe, A> CxxVectorUnsafe<T, A> {
    unsafe fn copied(src: LvalueRefUnsafe<Const<Self>>) -> (*mut T, usize) {
        let src = src.as_const_ptr();
        unsafe {
            let (from, len) = ((*src).start, (*src).len);
            let start = allocate_unsafe::<T>(len);
            for i in 0..len {
                prepare_unsafe(start.add(i));
                T::copy_constructor(start.add(i), LvalueRefUnsafe::bind(from.add(i)));
            }
            (start, len)
        }
    }
}

impl<T: Cpp17ErasableUnsafe<A> + ZeroInitializationUnsafe, A> CxxVectorUnsafe<T, A> {
    unsafe fn truncate(this: LvalueRefUnsafe<Self>, n: usize) {
        let this = this.as_ptr();
        unsafe {
            destroy_range_unsafe((*this).start.add(n), (*this).len - n);
            (*this).len = n;
        }
    }

    unsafe fn reallocate(this: LvalueRefUnsafe<Self>, new_cap: usize)
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            let new_start = allocate_unsafe::<T>(new_cap);
            relocate_unsafe::<T, A>(start, new_start, len);
            free_unsafe(start, cap);
            Self::set(LvalueRefUnsafe::bind(this), new_start, len, new_cap);
        }
    }

    unsafe fn insert_one<R>(
        this: LvalueRefUnsafe<Self>,
        pos: ParameterObjectUnsafe<RandomAccessIteratorUnsafe<T>>,
        value: R,
    ) -> RandomAccessIteratorUnsafe<T>
    where
        T: ConstructorUnsafe<(R,)> + MoveAssignableUnsafe + Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let p = Self::position(LvalueRefUnsafe::bind(this), &*pos.as_ptr());
            let mut value = Some(value);
            Self::insert_with(LvalueRefUnsafe::bind(this), p, 1, |dst| {
                T::constructor(dst, (value.take().unwrap(),))
            });
            RandomAccessIteratorUnsafe::Vec((*this).start.add(p))
        }
    }

    // [vector.capacity]/18: appends sz - size() copies of c to the sequence.
    unsafe fn append_with(this: LvalueRefUnsafe<Self>, n: usize, mut construct: impl FnMut(*mut T))
    where
        T: Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        unsafe {
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            if len + n <= cap {
                for k in 0..n {
                    prepare_unsafe(start.add(len + k));
                    construct(start.add(len + k));
                }
                (*this).len = len + n;
            } else {
                let new_cap = grown_capacity(len, n);
                let new_start = allocate_unsafe::<T>(new_cap);
                for k in 0..n {
                    prepare_unsafe(new_start.add(len + k));
                    construct(new_start.add(len + k));
                }
                relocate_unsafe::<T, A>(start, new_start, len);
                free_unsafe(start, cap);
                Self::set(LvalueRefUnsafe::bind(this), new_start, len + n, new_cap);
            }
        }
    }

    // [sequence.reqmts]/34: inserts n copies of t before p.
    unsafe fn insert_with(
        this: LvalueRefUnsafe<Self>,
        pos: usize,
        n: usize,
        mut construct: impl FnMut(*mut T),
    ) where
        T: MoveAssignableUnsafe + Cpp17MoveInsertableUnsafe<A>,
    {
        let this = this.as_ptr();
        if n == 0 {
            return;
        }
        unsafe {
            let (start, len, cap) = ((*this).start, (*this).len, (*this).cap);
            if pos == len {
                Self::append_with(LvalueRefUnsafe::bind(this), n, construct);
                return;
            }
            let tmp = allocate_unsafe::<T>(n);
            for k in 0..n {
                prepare_unsafe(tmp.add(k));
                construct(tmp.add(k));
            }
            if len + n > cap {
                let new_cap = grown_capacity(len, n);
                let new_start = allocate_unsafe::<T>(new_cap);
                relocate_unsafe::<T, A>(start, new_start, pos);
                relocate_unsafe::<T, A>(tmp, new_start.add(pos), n);
                relocate_unsafe::<T, A>(start.wrapping_add(pos), new_start.add(pos + n), len - pos);
                free_unsafe(start, cap);
                Self::set(LvalueRefUnsafe::bind(this), new_start, len + n, new_cap);
            } else {
                for i in (pos..len).rev() {
                    let (src, dst) = (start.add(i), start.add(i + n));
                    if i + n >= len {
                        prepare_unsafe(dst);
                        T::move_constructor(dst, RvalueRefUnsafe::bind(src));
                    } else {
                        T::move_assign(dst, RvalueRefUnsafe::bind(src));
                    }
                }
                for k in 0..n {
                    let (src, dst) = (tmp.add(k), start.add(pos + k));
                    if pos + k < len {
                        T::move_assign(dst, RvalueRefUnsafe::bind(src));
                    } else {
                        prepare_unsafe(dst);
                        T::move_constructor(dst, RvalueRefUnsafe::bind(src));
                    }
                }
                destroy_range_unsafe(tmp, n);
                (*this).len = len + n;
            }
            free_unsafe(tmp, n);
        }
    }
}

// The capacity after inserting n elements into a vector of len elements.
fn checked_element<T>(start: &Ptr<T>, len: usize, n: usize) -> Ptr<T> {
    if n >= len {
        panic!("out of bounds access")
    }
    start.offset(n)
}

// [vector.cons]/10: a vector is constructed from a range of forward iterators
// with no reallocations, and from a range of input iterators one element at a
// time.
pub trait RangeInsertion<T: 'static, A: 'static, I, U> {
    fn insert(
        this: LvalueRef<CxxVector<T, A>>,
        pos: usize,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
        construct: impl FnMut(Ptr<T>, Ptr<U>),
    );
}

impl<
    T: Cpp17MoveInsertable<A> + MoveAssignable + Destructible + ZeroInitialization + ByteRepr,
    A: 'static,
    I: CppInputIterator<U>,
    U: ByteRepr,
> RangeInsertion<T, A, I, U> for InputIteratorTag
{
    fn insert(
        this: LvalueRef<CxxVector<T, A>>,
        pos: usize,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
        mut construct: impl FnMut(Ptr<T>, Ptr<U>),
    ) {
        let this = this.as_pointer();
        let it = first.as_pointer();
        let last = last.as_pointer();
        let mut k = 0;
        while <I as NotEqualComparable>::is_not_equal(
            LvalueRef::bind(it.clone()),
            LvalueRef::bind(last.clone()),
        ) {
            let from =
                Indirection::indirection(LvalueRef::<Const<I>>::bind(it.clone())).as_pointer();
            CxxVector::<T, A>::insert_with(LvalueRef::bind(this.clone()), pos + k, 1, |dst| {
                construct(dst, from.clone())
            });
            PrefixIncrement::prefix_increment(LvalueRef::<I>::bind(it.clone()));
            k += 1;
        }
    }
}

impl<
    C: ForwardIteratorCategory,
    T: Cpp17MoveInsertable<A> + MoveAssignable + Destructible + ZeroInitialization + ByteRepr,
    A: 'static,
    I: CppInputIterator<U>,
    U: ByteRepr,
> RangeInsertion<T, A, I, U> for C
{
    fn insert(
        this: LvalueRef<CxxVector<T, A>>,
        pos: usize,
        first: ParameterObject<I>,
        last: ParameterObject<I>,
        mut construct: impl FnMut(Ptr<T>, Ptr<U>),
    ) {
        let it = first.as_pointer();
        let last = last.as_pointer();
        let mut from = Vec::new();
        while <I as NotEqualComparable>::is_not_equal(
            LvalueRef::bind(it.clone()),
            LvalueRef::bind(last.clone()),
        ) {
            from.push(
                Indirection::indirection(LvalueRef::<Const<I>>::bind(it.clone())).as_pointer(),
            );
            PrefixIncrement::prefix_increment(LvalueRef::<I>::bind(it.clone()));
        }
        let mut from = from.into_iter();
        CxxVector::<T, A>::insert_with(this, pos, from.len(), |dst| {
            construct(dst, from.next().unwrap())
        });
    }
}

pub trait RangeInsertionUnsafe<T, A, I, U> {
    /// # Safety
    /// `this` points to a live vector, `pos` is at most its length, and
    /// `[first, last)` is a range of live objects outside of it.
    unsafe fn insert(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        pos: usize,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
        construct: impl FnMut(*mut T, *const U),
    );
}

impl<
    T: Cpp17MoveInsertableUnsafe<A>
        + MoveAssignableUnsafe
        + DestructibleUnsafe
        + ZeroInitializationUnsafe,
    A,
    I: CppInputIteratorUnsafe<U>,
    U,
> RangeInsertionUnsafe<T, A, I, U> for InputIteratorTag
{
    unsafe fn insert(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        pos: usize,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
        mut construct: impl FnMut(*mut T, *const U),
    ) {
        let this = this.as_ptr();
        unsafe {
            let it = first.as_ptr();
            let last = last.as_ptr();
            let mut k = 0;
            while <I as NotEqualComparableUnsafe>::is_not_equal(
                LvalueRefUnsafe::bind(it),
                LvalueRefUnsafe::bind(last),
            ) {
                let from =
                    IndirectionUnsafe::indirection(LvalueRefUnsafe::<Const<I>>::bind(it)).as_ptr();
                CxxVectorUnsafe::<T, A>::insert_with(
                    LvalueRefUnsafe::bind(this),
                    pos + k,
                    1,
                    |dst| construct(dst, from),
                );
                PrefixIncrementUnsafe::prefix_increment(LvalueRefUnsafe::<I>::bind(it));
                k += 1;
            }
        }
    }
}

impl<
    C: ForwardIteratorCategory,
    T: Cpp17MoveInsertableUnsafe<A>
        + MoveAssignableUnsafe
        + DestructibleUnsafe
        + ZeroInitializationUnsafe,
    A,
    I: CppInputIteratorUnsafe<U>,
    U,
> RangeInsertionUnsafe<T, A, I, U> for C
{
    unsafe fn insert(
        this: LvalueRefUnsafe<CxxVectorUnsafe<T, A>>,
        pos: usize,
        first: ParameterObjectUnsafe<I>,
        last: ParameterObjectUnsafe<I>,
        mut construct: impl FnMut(*mut T, *const U),
    ) {
        unsafe {
            let it = first.as_ptr();
            let last = last.as_ptr();
            let mut from = Vec::new();
            while <I as NotEqualComparableUnsafe>::is_not_equal(
                LvalueRefUnsafe::bind(it),
                LvalueRefUnsafe::bind(last),
            ) {
                from.push(
                    IndirectionUnsafe::indirection(LvalueRefUnsafe::<Const<I>>::bind(it))
                        .as_ptr()
                        .cast_const(),
                );
                PrefixIncrementUnsafe::prefix_increment(LvalueRefUnsafe::<I>::bind(it));
            }
            let mut from = from.into_iter();
            CxxVectorUnsafe::<T, A>::insert_with(this, pos, from.len(), |dst| {
                construct(dst, from.next().unwrap())
            });
        }
    }
}

fn grown_capacity(len: usize, n: usize) -> usize {
    len + len.max(n)
}

fn allocate<T: ZeroInitialization>(n: usize) -> Ptr<T> {
    if n == 0 {
        return Ptr::null();
    }
    Ptr::alloc_array((0..n).map(|_| T::zero_init()).collect())
}

fn free<T>(start: Ptr<T>) {
    if !start.is_null() {
        start.delete();
    }
}

// Destroys the object that p points to, which leaves its storage zero
// initialized.
fn destroy_at<T: Destructible + ZeroInitialization + ByteRepr>(p: Ptr<T>) {
    T::destroy(p.clone());
    p.write(T::zero_init());
}

// Destroys the n objects at start, whose storage is about to be freed.
fn destroy_range<T: Destructible>(start: Ptr<T>, n: usize) {
    for i in 0..n {
        T::destroy(start.offset(i));
    }
}

// Moves the n objects at from, whose storage is about to be freed, to the
// storage at to.
fn relocate<T: Cpp17MoveInsertable<A> + Destructible, A>(from: Ptr<T>, to: Ptr<T>, n: usize) {
    for i in 0..n {
        <T as Constructor<(MoveIfNoexceptType<T>,)>>::constructor(
            to.offset(i),
            (move_if_noexcept(from.offset(i).bind_lvalue()),),
        );
        T::destroy(from.offset(i));
    }
}

/// # Safety
/// `start` points to `len` objects.
unsafe fn checked_element_unsafe<T>(start: *mut T, len: usize, n: usize) -> *mut T {
    if n >= len {
        panic!("out of bounds access")
    }
    unsafe { start.add(n) }
}

fn allocate_unsafe<T>(n: usize) -> *mut T {
    if n == 0 {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::<[T]>::new_uninit_slice(n)).cast()
}

/// # Safety
/// `start` is null, or the start of an allocation of `cap` objects, none of
/// which is alive.
unsafe fn free_unsafe<T>(start: *mut T, cap: usize) {
    if !start.is_null() {
        let slots = std::ptr::slice_from_raw_parts_mut(start.cast::<MaybeUninit<T>>(), cap);
        drop(unsafe { Box::from_raw(slots) });
    }
}

// Makes the uninitialized storage that p points to hold a zero-initialized
// object, which a constructor overwrites.
/// # Safety
/// `p` points to uninitialized storage.
unsafe fn prepare_unsafe<T: ZeroInitializationUnsafe>(p: *mut T) {
    unsafe { p.write(T::zero_init()) }
}

/// # Safety
/// `p` points to a live object, whose storage is left uninitialized.
unsafe fn destroy_at_unsafe<T: DestructibleUnsafe>(p: *mut T) {
    unsafe {
        T::destroy(p);
        std::ptr::drop_in_place(p);
    }
}

/// # Safety
/// `start` points to `n` live objects, or `n` is 0.
unsafe fn destroy_range_unsafe<T: DestructibleUnsafe>(start: *mut T, n: usize) {
    for i in 0..n {
        unsafe { destroy_at_unsafe(start.add(i)) };
    }
}

/// # Safety
/// `from` points to `n` live objects, and `to` to storage for `n` objects.
unsafe fn relocate_unsafe<
    T: Cpp17MoveInsertableUnsafe<A> + DestructibleUnsafe + ZeroInitializationUnsafe,
    A,
>(
    from: *mut T,
    to: *mut T,
    n: usize,
) {
    for i in 0..n {
        unsafe {
            prepare_unsafe(to.add(i));
            <T as ConstructorUnsafe<(MoveIfNoexceptTypeUnsafe<T>,)>>::constructor(
                to.add(i),
                (move_if_noexcept_unsafe(from.add(i).bind_lvalue()),),
            );
            destroy_at_unsafe(from.add(i));
        }
    }
}

impl<T: ByteRepr> ByteRepr for Vec<T> {}

impl<T> crate::IsNothrowMoveConstructible for Vec<T> {
    type Type = crate::TrueType;
}

impl<T: crate::IsCopyConstructible> crate::IsCopyConstructible for Vec<T> {
    type Type = T::Type;
}

impl<T: 'static> FnPtrArg for Vec<T> {
    #[inline]
    fn to_repr(self) -> ArgRepr {
        ArgRepr::Record(Box::new(self))
    }
    fn from_repr(r: ArgRepr) -> Self {
        record_from_repr(r)
    }
}

crate::constructor::impl_move_by_take!(<T> Vec<T>);

// TODO: destroy the elements; this destructor does nothing.
impl<T> crate::Destructible for Vec<T> {
    fn destroy(_this: Ptr<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<T> crate::DestructibleUnsafe for Vec<T> {
    unsafe fn destroy(_this: *mut Self) {}
}

// A vector is copied by copying its elements, each with its copy constructor.
impl<T: CopyConstructible + ZeroInitialization + ByteRepr> Constructor<(LvalueRef<Const<Self>>,)>
    for Vec<T>
{
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        this.write(T::copied_elems(&src.as_pointer()));
    }
}

impl<T: CopyConstructible + ZeroInitialization + ByteRepr> CopyAssignable for Vec<T> {
    fn copy_assign(this: Ptr<Self>, src: LvalueRef<Const<Self>>) -> Ptr<Self> {
        this.write(T::copied_elems(&src.as_pointer()));
        this.clone()
    }
}

unsafe fn copied_elems_unsafe<T: CopyConstructibleUnsafe>(src: *const Vec<T>) -> Vec<T> {
    unsafe {
        (*src)
            .iter()
            .map(|elem| copy_constructed_unsafe(elem))
            .collect()
    }
}

impl<T: CopyConstructibleUnsafe> ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Vec<T> {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        let src = src.as_const_ptr();
        unsafe { std::ptr::write(this, copied_elems_unsafe(src)) }
    }
}

impl<T: CopyConstructibleUnsafe> CopyAssignableUnsafe for Vec<T> {
    unsafe fn copy_assign(this: *mut Self, src: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        let src = src.as_const_ptr();
        unsafe { *this = copied_elems_unsafe(src) };
        this
    }
}

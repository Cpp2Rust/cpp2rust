// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;

use std::rc::Rc;

use crate::{
    Addition, AdditionAssignment, AdditionAssignmentUnsafe, AdditionUnsafe, ByteRepr, Const,
    CopyAssignable, CopyAssignableUnsafe, CopyConstructible, CopyConstructibleUnsafe,
    DefaultConstructible, DefaultConstructibleUnsafe, Destructible, DestructibleUnsafe,
    EqualityComparable, EqualityComparableUnsafe, Indirection, IndirectionUnsafe, LvalueRef,
    LvalueRefUnsafe, MapNode, MapNodeUnsafe, PostfixDecrement, PostfixDecrementUnsafe,
    PostfixIncrement, PostfixIncrementUnsafe, PrefixDecrement, PrefixDecrementUnsafe,
    PrefixIncrement, PrefixIncrementUnsafe, Ptr, RemoveCvref, Subscripting, SubscriptingUnsafe,
    Subtraction, SubtractionAssignment, SubtractionAssignmentUnsafe, SubtractionUnsafe, Swappable,
    SwappableUnsafe, TotallyOrdered, TotallyOrderedUnsafe, Value, ZeroInitialization,
    ZeroInitializationUnsafe,
};

pub trait CppIterator<T: ByteRepr>:
    CopyConstructible
    + CopyAssignable
    + Destructible
    + Swappable
    + ByteRepr
    + Indirection<IndirectionResult: RemoveCvref<Type = T> + ZeroInitialization>
    + PrefixIncrement<PrefixIncrementResult = LvalueRef<Self>>
    + PostfixIncrement<PostfixIncrementResult = Self>
{
}

impl<I, T: ByteRepr> CppIterator<T> for I where
    I: CopyConstructible
        + CopyAssignable
        + Destructible
        + Swappable
        + ByteRepr
        + Indirection<IndirectionResult: RemoveCvref<Type = T> + ZeroInitialization>
        + PrefixIncrement<PrefixIncrementResult = LvalueRef<Self>>
        + PostfixIncrement<PostfixIncrementResult = Self>
{
}

pub trait CppInputIterator<T: ByteRepr>: CppIterator<T> + EqualityComparable {}

impl<I, T: ByteRepr> CppInputIterator<T> for I where I: CppIterator<T> + EqualityComparable {}

pub trait CppOutputIterator<T: ByteRepr>: CppIterator<T> {}

impl<I, T: ByteRepr> CppOutputIterator<T> for I where I: CppIterator<T> {}

pub trait CppForwardIterator<T: ByteRepr>: CppInputIterator<T> + DefaultConstructible {}

impl<I, T: ByteRepr> CppForwardIterator<T> for I where I: CppInputIterator<T> + DefaultConstructible {}

pub trait CppBidirectionalIterator<T: ByteRepr>:
    CppForwardIterator<T>
    + PrefixDecrement<PrefixDecrementResult = LvalueRef<Self>>
    + PostfixDecrement<PostfixDecrementResult = Self>
{
}

impl<I, T: ByteRepr> CppBidirectionalIterator<T> for I where
    I: CppForwardIterator<T>
        + PrefixDecrement<PrefixDecrementResult = LvalueRef<Self>>
        + PostfixDecrement<PostfixDecrementResult = Self>
{
}

pub trait CppRandomAccessIterator<T: ByteRepr>:
    CppBidirectionalIterator<T>
    + TotallyOrdered
    + AdditionAssignment<isize, AdditionAssignmentResult = LvalueRef<Self>>
    + SubtractionAssignment<isize, SubtractionAssignmentResult = LvalueRef<Self>>
    + Addition<isize, AdditionResult = Self>
    + Subtraction<isize, SubtractionResult = Self>
    + Subtraction<Self, SubtractionResult = isize>
    + Subscripting<isize, SubscriptingResult = LvalueRef<T>>
{
}

impl<I, T: ByteRepr> CppRandomAccessIterator<T> for I where
    I: CppBidirectionalIterator<T>
        + TotallyOrdered
        + AdditionAssignment<isize, AdditionAssignmentResult = LvalueRef<Self>>
        + SubtractionAssignment<isize, SubtractionAssignmentResult = LvalueRef<Self>>
        + Addition<isize, AdditionResult = Self>
        + Subtraction<isize, SubtractionResult = Self>
        + Subtraction<Self, SubtractionResult = isize>
        + Subscripting<isize, SubscriptingResult = LvalueRef<T>>
{
}

// [iterator.tags]: the categories of iterators. A tag derives from the tags
// of the categories that it refines, which here are its supertraits.
pub trait InputIteratorCategory {}

pub trait OutputIteratorCategory {}

pub trait ForwardIteratorCategory: InputIteratorCategory {}

pub trait BidirectionalIteratorCategory: ForwardIteratorCategory {}

pub trait RandomAccessIteratorCategory: BidirectionalIteratorCategory {}

pub trait ContiguousIteratorCategory: RandomAccessIteratorCategory {}

pub struct InputIteratorTag;

pub struct OutputIteratorTag;

pub struct ForwardIteratorTag;

pub struct BidirectionalIteratorTag;

pub struct RandomAccessIteratorTag;

pub struct ContiguousIteratorTag;

macro_rules! iterator_tag {
    ($tag:ty: $($category:ident),*) => {
        $(impl $category for $tag {})*
    };
}

iterator_tag!(InputIteratorTag: InputIteratorCategory);
iterator_tag!(OutputIteratorTag: OutputIteratorCategory);
iterator_tag!(ForwardIteratorTag: InputIteratorCategory, ForwardIteratorCategory);
iterator_tag!(
    BidirectionalIteratorTag: InputIteratorCategory,
    ForwardIteratorCategory,
    BidirectionalIteratorCategory
);
iterator_tag!(
    RandomAccessIteratorTag: InputIteratorCategory,
    ForwardIteratorCategory,
    BidirectionalIteratorCategory,
    RandomAccessIteratorCategory
);
iterator_tag!(
    ContiguousIteratorTag: InputIteratorCategory,
    ForwardIteratorCategory,
    BidirectionalIteratorCategory,
    RandomAccessIteratorCategory,
    ContiguousIteratorCategory
);

// [iterator.traits]: std::iterator_traits<I>.
pub trait IteratorTraits {
    type DifferenceType;
    type ValueType;
    type Pointer;
    type Reference;
    type IteratorCategory;
}

macro_rules! iterator_traits {
    (<$t:ident $(: $bound:path)?> $ty:ty, $pointer:ty, $reference:ty, $category:ty) => {
        impl<$t $(: $bound)?> IteratorTraits for $ty {
            type DifferenceType = isize;
            type ValueType = $t;
            type Pointer = $pointer;
            type Reference = $reference;
            type IteratorCategory = $category;
        }
    };
}

// [iterator.traits]/5: the iterator category of a pointer is
// random_access_iterator_tag.
iterator_traits!(<T: ByteRepr> Ptr<T>, Ptr<T>, LvalueRef<T>, RandomAccessIteratorTag);
iterator_traits!(<T: ZeroInitializationUnsafe> *mut T, *mut T, LvalueRefUnsafe<T>, RandomAccessIteratorTag);
iterator_traits!(
    <T: ZeroInitializationUnsafe> *const T,
    *const T,
    LvalueRefUnsafe<T>,
    RandomAccessIteratorTag
);

pub trait CppIteratorUnsafe<T>:
    CopyConstructibleUnsafe
    + CopyAssignableUnsafe
    + DestructibleUnsafe
    + SwappableUnsafe
    + IndirectionUnsafe<IndirectionResult: RemoveCvref<Type = T> + ZeroInitializationUnsafe>
    + PrefixIncrementUnsafe<PrefixIncrementResult = LvalueRefUnsafe<Self>>
    + PostfixIncrementUnsafe<PostfixIncrementResult = Self>
{
}

impl<I, T> CppIteratorUnsafe<T> for I where
    I: CopyConstructibleUnsafe
        + CopyAssignableUnsafe
        + DestructibleUnsafe
        + SwappableUnsafe
        + IndirectionUnsafe<IndirectionResult: RemoveCvref<Type = T> + ZeroInitializationUnsafe>
        + PrefixIncrementUnsafe<PrefixIncrementResult = LvalueRefUnsafe<Self>>
        + PostfixIncrementUnsafe<PostfixIncrementResult = Self>
{
}

pub trait CppInputIteratorUnsafe<T>: CppIteratorUnsafe<T> + EqualityComparableUnsafe {}

impl<I, T> CppInputIteratorUnsafe<T> for I where I: CppIteratorUnsafe<T> + EqualityComparableUnsafe {}

pub trait CppOutputIteratorUnsafe<T>: CppIteratorUnsafe<T> {}

impl<I, T> CppOutputIteratorUnsafe<T> for I where I: CppIteratorUnsafe<T> {}

pub trait CppForwardIteratorUnsafe<T>:
    CppInputIteratorUnsafe<T> + DefaultConstructibleUnsafe
{
}

impl<I, T> CppForwardIteratorUnsafe<T> for I where
    I: CppInputIteratorUnsafe<T> + DefaultConstructibleUnsafe
{
}

pub trait CppBidirectionalIteratorUnsafe<T>:
    CppForwardIteratorUnsafe<T>
    + PrefixDecrementUnsafe<PrefixDecrementResult = LvalueRefUnsafe<Self>>
    + PostfixDecrementUnsafe<PostfixDecrementResult = Self>
{
}

impl<I, T> CppBidirectionalIteratorUnsafe<T> for I where
    I: CppForwardIteratorUnsafe<T>
        + PrefixDecrementUnsafe<PrefixDecrementResult = LvalueRefUnsafe<Self>>
        + PostfixDecrementUnsafe<PostfixDecrementResult = Self>
{
}

pub trait CppRandomAccessIteratorUnsafe<T>:
    CppBidirectionalIteratorUnsafe<T>
    + TotallyOrderedUnsafe
    + AdditionAssignmentUnsafe<isize, AdditionAssignmentResult = LvalueRefUnsafe<Self>>
    + SubtractionAssignmentUnsafe<isize, SubtractionAssignmentResult = LvalueRefUnsafe<Self>>
    + AdditionUnsafe<isize, AdditionResult = Self>
    + SubtractionUnsafe<isize, SubtractionResult = Self>
    + SubtractionUnsafe<Self, SubtractionResult = isize>
    + SubscriptingUnsafe<isize, SubscriptingResult = LvalueRefUnsafe<T>>
{
}

impl<I, T> CppRandomAccessIteratorUnsafe<T> for I where
    I: CppBidirectionalIteratorUnsafe<T>
        + TotallyOrderedUnsafe
        + AdditionAssignmentUnsafe<isize, AdditionAssignmentResult = LvalueRefUnsafe<Self>>
        + SubtractionAssignmentUnsafe<isize, SubtractionAssignmentResult = LvalueRefUnsafe<Self>>
        + AdditionUnsafe<isize, AdditionResult = Self>
        + SubtractionUnsafe<isize, SubtractionResult = Self>
        + SubtractionUnsafe<Self, SubtractionResult = isize>
        + SubscriptingUnsafe<isize, SubscriptingResult = LvalueRefUnsafe<T>>
{
}

macro_rules! step_operators {
    (increment $($rest:tt)*) => {
        step_operators!(@impl prefix_increment postfix_increment $($rest)*);
    };
    (decrement $($rest:tt)*) => {
        step_operators!(@impl prefix_decrement postfix_decrement $($rest)*);
    };
    (@impl $prefix_fn:ident $postfix_fn:ident $ty:ty, |$it:ident| $step:expr) => {
        crate::operators!(
            <T: ByteRepr> $ty,
            $prefix_fn = |__return, this| -> LvalueRef<Self> {
                this.with_mut(|$it: &mut Self| $step);
                __return.write(LvalueRef::bind(this));
            },
            $postfix_fn = |__return, this| -> Self {
                __return.write(this.with_mut(|$it: &mut Self| {
                    let old = $it.clone();
                    $step;
                    old
                }));
            },
        );
    };
}

macro_rules! step_operators_unsafe {
    (increment $($rest:tt)*) => {
        step_operators_unsafe!(@impl prefix_increment postfix_increment $($rest)*);
    };
    (decrement $($rest:tt)*) => {
        step_operators_unsafe!(@impl prefix_decrement postfix_decrement $($rest)*);
    };
    (@impl $prefix_fn:ident $postfix_fn:ident $ty:ty, |$it:ident| $step:expr) => {
        crate::operators_unsafe!(
            <T> $ty,
            $prefix_fn = |__return, this| -> LvalueRefUnsafe<Self> {
                let $it: &mut Self = unsafe { &mut *this };
                $step;
                unsafe { __return.write(LvalueRefUnsafe::bind(this)) };
            },
            $postfix_fn = |__return, this| -> Self {
                let $it: &mut Self = unsafe { &mut *this };
                let old = $it.clone();
                $step;
                unsafe { __return.write(old) };
            },
        );
    };
}

macro_rules! bidirectional_operators {
    ($ty:ty, |$it:ident| deref: $deref:expr, next: $next:expr, prev: $prev:expr) => {
        crate::operators!(
            <T: ByteRepr> $ty,
            indirection = |__return, this| -> LvalueRef<T> {
                __return.write(LvalueRef::bind(this.with(|$it: &Self| $deref)));
            },
        );

        step_operators!(increment $ty, |$it| $next);
        step_operators!(decrement $ty, |$it| $prev);

    };
}

macro_rules! bidirectional_operators_unsafe {
    ($ty:ty, |$it:ident| deref: $deref:expr, next: $next:expr, prev: $prev:expr) => {
        crate::operators_unsafe!(
            <T> $ty,
            indirection = |__return, this| -> LvalueRefUnsafe<T> {
                let $it: &Self = unsafe { &*this };
                unsafe { __return.write(LvalueRefUnsafe::bind($deref)) };
            },
        );

        step_operators_unsafe!(increment $ty, |$it| $next);
        step_operators_unsafe!(decrement $ty, |$it| $prev);

    };
}

pub enum BidirectionalIterator<T> {
    Map(Value<MapNode<T>>),
}

impl<T> crate::ZeroInitialization for BidirectionalIterator<T> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<T> Default for BidirectionalIterator<T> {
    fn default() -> Self {
        Self::Map(MapNode::header())
    }
}

impl<T: 'static> crate::Constructor<()> for BidirectionalIterator<T> {
    fn constructor(this: Ptr<Self>, _: ()) {
        this.write(Self::default());
    }
}

impl<T> Clone for BidirectionalIterator<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Map(node) => Self::Map(node.clone()),
        }
    }
}

impl<T: 'static> ByteRepr for BidirectionalIterator<T> {}

iterator_traits!(
    <T: ByteRepr> BidirectionalIterator<T>,
    Ptr<T>,
    LvalueRef<T>,
    BidirectionalIteratorTag
);

crate::operators!(
    <T: 'static> BidirectionalIterator<T>,
    is_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Map(a), Self::Map(b)) => Rc::ptr_eq(a, b),
        })
    }),
    is_not_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Map(a), Self::Map(b)) => !Rc::ptr_eq(a, b),
        })
    }),
);

bidirectional_operators!(
    BidirectionalIterator<T>,
    |it| deref: match it {
        Self::Map(node) => MapNode::value(node),
    },
    next: match it {
        Self::Map(node) => *node = MapNode::next(node),
    },
    prev: match it {
        Self::Map(node) => *node = MapNode::prev(node),
    }
);

pub enum BidirectionalIteratorUnsafe<T> {
    Map(*mut MapNodeUnsafe<T>),
}

impl<T> Default for BidirectionalIteratorUnsafe<T> {
    fn default() -> Self {
        Self::Map(std::ptr::null_mut())
    }
}

impl<T> crate::ConstructorUnsafe<()> for BidirectionalIteratorUnsafe<T> {
    unsafe fn constructor(this: *mut Self, _: ()) {
        unsafe { std::ptr::write(this, Self::default()) }
    }
}

impl<T> crate::ZeroInitializationUnsafe for BidirectionalIteratorUnsafe<T> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<T> Clone for BidirectionalIteratorUnsafe<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Map(node) => Self::Map(*node),
        }
    }
}

iterator_traits!(
    <T: ZeroInitializationUnsafe> BidirectionalIteratorUnsafe<T>,
    *mut T,
    LvalueRefUnsafe<T>,
    BidirectionalIteratorTag
);

crate::operators_unsafe!(
    <T> BidirectionalIteratorUnsafe<T>,
    is_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Map(a), Self::Map(b)) => a == b,
        }
    },
    is_not_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Map(a), Self::Map(b)) => a != b,
        }
    },
);

bidirectional_operators_unsafe!(
    BidirectionalIteratorUnsafe<T>,
    |it| deref: match it {
        Self::Map(node) => MapNodeUnsafe::value(*node),
    },
    next: match it {
        Self::Map(node) => *node = MapNodeUnsafe::next(*node),
    },
    prev: match it {
        Self::Map(node) => *node = MapNodeUnsafe::prev(*node),
    }
);

macro_rules! random_access_iterator {
    ($name:ident, $ptr:ty, $null:expr, $offset:expr, $distance:expr) => {
        pub enum $name<T> {
            Vec($ptr),
        }

        impl<T> Default for $name<T> {
            fn default() -> Self {
                Self::Vec($null)
            }
        }

        impl<T: 'static> crate::Constructor<()> for $name<T> {
            fn constructor(this: Ptr<Self>, _: ()) {
                this.write(Self::default());
            }
        }

        impl<T> crate::ConstructorUnsafe<()> for $name<T> {
            unsafe fn constructor(this: *mut Self, _: ()) {
                unsafe { std::ptr::write(this, Self::default()) }
            }
        }

        impl<T> crate::ZeroInitialization for $name<T> {
            fn zero_init() -> Self {
                Self::default()
            }
        }

        impl<T> crate::ZeroInitializationUnsafe for $name<T> {
            unsafe fn zero_init() -> Self {
                Self::default()
            }
        }

        impl<T> Clone for $name<T> {
            fn clone(&self) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec(p.clone()),
                }
            }
        }

        impl<T: 'static> ByteRepr for $name<T> {}

        impl<T> $name<T> {
            fn pointer(&self) -> $ptr {
                match self {
                    Self::Vec(p) => p.clone(),
                }
            }

            fn advanced(&self, n: isize) -> Self {
                match self {
                    Self::Vec(p) => Self::Vec(($offset)(p, n)),
                }
            }

            fn distance(&self, from: &Self) -> isize {
                match (self, from) {
                    (Self::Vec(a), Self::Vec(b)) => ($distance)(a, b),
                }
            }
        }
    };
}

random_access_iterator!(
    RandomAccessIterator,
    Ptr<T>,
    Ptr::null(),
    |p: &Ptr<T>, n: isize| p.offset(n),
    |a: &Ptr<T>, b: &Ptr<T>| a.get_offset() as isize - b.get_offset() as isize
);

impl<T> RandomAccessIterator<T> {
    pub fn index(&self) -> usize {
        match self {
            Self::Vec(p) => p.get_offset(),
        }
    }
}

random_access_iterator!(
    RandomAccessIteratorUnsafe,
    *mut T,
    std::ptr::null_mut(),
    |p: &*mut T, n: isize| p.wrapping_offset(n),
    |a: &*mut T, b: &*mut T| unsafe { a.offset_from(*b) }
);

iterator_traits!(
    <T: ByteRepr> RandomAccessIterator<T>,
    Ptr<T>,
    LvalueRef<T>,
    RandomAccessIteratorTag
);
iterator_traits!(
    <T: ZeroInitializationUnsafe> RandomAccessIteratorUnsafe<T>,
    *mut T,
    LvalueRefUnsafe<T>,
    RandomAccessIteratorTag
);

bidirectional_operators!(
    RandomAccessIterator<T>,
    |it| deref: it.pointer(),
    next: *it = it.advanced(1),
    prev: *it = it.advanced(-1)
);

crate::operators!(
    <T: ByteRepr> RandomAccessIterator<T>,
    isize,
    addition_assignment = |__return, lhs, rhs| -> LvalueRef<Self> {
        let n = rhs.read();
        lhs.with_mut(|it| *it = it.advanced(n));
        __return.write(LvalueRef::bind(lhs));
    },
    subtraction_assignment = |__return, lhs, rhs| -> LvalueRef<Self> {
        let n = rhs.read();
        lhs.with_mut(|it| *it = it.advanced(-n));
        __return.write(LvalueRef::bind(lhs));
    },
    addition = |__return, lhs, rhs| -> Self {
        let n = rhs.read();
        __return.write(lhs.with(|it| it.advanced(n)));
    },
    subtraction = |__return, lhs, rhs| -> Self {
        let n = rhs.read();
        __return.write(lhs.with(|it| it.advanced(-n)));
    },
    subscripting = |__return, lhs, rhs| -> LvalueRef<T> {
        let n = rhs.read();
        __return.write(LvalueRef::bind(lhs.with(|it| it.advanced(n).pointer())));
    },
);

crate::operators!(
    <T: ByteRepr> isize,
    RandomAccessIterator<T>,
    addition = |__return, lhs, rhs| -> RandomAccessIterator<T> {
        let n = lhs.read();
        __return.write(rhs.with(|it| it.advanced(n)));
    },
);

bidirectional_operators_unsafe!(
    RandomAccessIteratorUnsafe<T>,
    |it| deref: it.pointer(),
    next: *it = it.advanced(1),
    prev: *it = it.advanced(-1)
);

crate::operators_unsafe!(
    <T> RandomAccessIteratorUnsafe<T>,
    isize,
    addition_assignment = |__return, lhs, rhs| -> LvalueRefUnsafe<Self> {
        unsafe { *lhs = (*lhs).advanced(*rhs) };
        unsafe { __return.write(LvalueRefUnsafe::bind(lhs)) };
    },
    subtraction_assignment = |__return, lhs, rhs| -> LvalueRefUnsafe<Self> {
        unsafe { *lhs = (*lhs).advanced(-*rhs) };
        unsafe { __return.write(LvalueRefUnsafe::bind(lhs)) };
    },
    addition = |__return, lhs, rhs| -> Self { unsafe { __return.write((*lhs).advanced(*rhs)) } },
    subtraction = |__return, lhs, rhs| -> Self {
        unsafe { __return.write((*lhs).advanced(-*rhs)) }
    },
    subscripting = |__return, lhs, rhs| -> LvalueRefUnsafe<T> {
        unsafe { __return.write(LvalueRefUnsafe::bind((*lhs).advanced(*rhs).pointer())) }
    },
);

crate::operators_unsafe!(
    <T> isize,
    RandomAccessIteratorUnsafe<T>,
    addition = |__return, lhs, rhs| -> RandomAccessIteratorUnsafe<T> {
        unsafe { __return.write((*rhs).advanced(*lhs)) }
    },
);

crate::constructor::impl_trivial_copy_move!(
    <T> BidirectionalIterator<T>, <T> RandomAccessIterator<T>,
    <T> BidirectionalIteratorUnsafe<T>, <T> RandomAccessIteratorUnsafe<T>,
);

crate::operators!(
    <T: ByteRepr> RandomAccessIterator<T>,
    subtraction = |__return, this, rhs| -> isize {
        __return.write(this.with(|a| rhs.with(|b| a.distance(b))));
    },
    is_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a == b,
        })
    }),
    is_not_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a != b,
        })
    }),
    is_less = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a < b,
        })
    }),
    is_greater = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a > b,
        })
    }),
    is_less_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a <= b,
        })
    }),
    is_greater_equal = |this, rhs| this.with(|a| {
        rhs.with(|b| match (a, b) {
            (Self::Vec(a), Self::Vec(b)) => a >= b,
        })
    }),
);

crate::operators_unsafe!(
    <T> RandomAccessIteratorUnsafe<T>,
    subtraction = |__return, this, rhs| -> isize {
        unsafe { __return.write((*this).distance(&*rhs)) }
    },
    is_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a == b,
        }
    },
    is_not_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a != b,
        }
    },
    is_less = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a < b,
        }
    },
    is_greater = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a > b,
        }
    },
    is_less_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a <= b,
        }
    },
    is_greater_equal = |this, rhs| unsafe {
        match (&*this, &*rhs) {
            (Self::Vec(a), Self::Vec(b)) => a >= b,
        }
    },
);

pub struct Iterator<I: Destructible + ByteRepr, S: Destructible + ByteRepr = I> {
    begin: Value<I>,
    end: Value<S>,
    started: bool,
}

impl<I: Destructible + ByteRepr, S: Destructible + ByteRepr> Iterator<I, S> {
    pub fn new(begin: I, end: S) -> Self {
        Self {
            begin: Rc::new(RefCell::new(begin)),
            end: Rc::new(RefCell::new(end)),
            started: false,
        }
    }
}

impl<I, S> std::iter::Iterator for Iterator<I, S>
where
    I: Destructible
        + PrefixIncrement<PrefixIncrementResult: ZeroInitialization>
        + crate::NotEqualComparable<S>,
    S: Destructible + ByteRepr,
{
    type Item = Ptr<I>;

    fn next(&mut self) -> Option<Ptr<I>> {
        let begin = crate::AsPointer::<I>::as_pointer(&self.begin);
        if std::mem::replace(&mut self.started, true) {
            let __r: Value<<I as PrefixIncrement>::PrefixIncrementResult> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            PrefixIncrement::prefix_increment(
                crate::AsPointer::as_pointer(&__r),
                LvalueRef::<I>::bind(begin.clone()),
            );
        }
        let end = crate::AsPointer::<S>::as_pointer(&self.end);
        if !crate::NotEqualComparable::is_not_equal(
            LvalueRef::<Const<I>>::bind(begin.clone()),
            LvalueRef::<Const<S>>::bind(end),
        ) {
            return None;
        }
        Some(begin)
    }
}

impl<I: Destructible + ByteRepr, S: Destructible + ByteRepr> Drop for Iterator<I, S> {
    fn drop(&mut self) {
        Destructible::destroy(crate::AsPointer::<S>::as_pointer(&self.end));
        Destructible::destroy(crate::AsPointer::<I>::as_pointer(&self.begin));
    }
}

pub struct IteratorUnsafe<I: DestructibleUnsafe, S: DestructibleUnsafe = I> {
    begin: I,
    end: S,
    started: bool,
}

impl<I: DestructibleUnsafe, S: DestructibleUnsafe> IteratorUnsafe<I, S> {
    pub fn new(begin: I, end: S) -> Self {
        Self {
            begin,
            end,
            started: false,
        }
    }
}

impl<I, S> std::iter::Iterator for IteratorUnsafe<I, S>
where
    I: DestructibleUnsafe
        + PrefixIncrementUnsafe<PrefixIncrementResult: ZeroInitializationUnsafe>
        + crate::NotEqualComparableUnsafe<S>,
    S: DestructibleUnsafe + crate::ZeroInitializationUnsafe,
{
    type Item = *mut I;

    fn next(&mut self) -> Option<*mut I> {
        let begin = &raw mut self.begin;
        unsafe {
            if std::mem::replace(&mut self.started, true) {
                let mut __r: <I as PrefixIncrementUnsafe>::PrefixIncrementResult =
                    ZeroInitializationUnsafe::zero_init();
                PrefixIncrementUnsafe::prefix_increment(
                    &raw mut __r,
                    LvalueRefUnsafe::<I>::bind(begin),
                );
            }
            if !crate::NotEqualComparableUnsafe::is_not_equal(
                LvalueRefUnsafe::<Const<I>>::bind(begin),
                LvalueRefUnsafe::<Const<S>>::bind(&raw const self.end),
            ) {
                return None;
            }
        }
        Some(begin)
    }
}

impl<I: DestructibleUnsafe, S: DestructibleUnsafe> Drop for IteratorUnsafe<I, S> {
    fn drop(&mut self) {
        unsafe {
            DestructibleUnsafe::destroy(&raw mut self.end);
            DestructibleUnsafe::destroy(&raw mut self.begin);
        }
    }
}

pub trait CppRange {
    type Iter;
    fn begin(&self) -> Self::Iter;
    fn end(&self) -> Self::Iter;
}

impl<T> CppRange for Vec<T> {
    type Iter = RandomAccessIteratorUnsafe<T>;
    fn begin(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.as_ptr().cast_mut())
    }
    fn end(&self) -> Self::Iter {
        RandomAccessIteratorUnsafe::Vec(self.as_ptr().wrapping_add(self.len()).cast_mut())
    }
}

impl<T> CppRange for Ptr<T> {
    type Iter = RandomAccessIterator<T>;
    fn begin(&self) -> Self::Iter {
        RandomAccessIterator::Vec(self.clone())
    }
    fn end(&self) -> Self::Iter {
        RandomAccessIterator::Vec(self.to_end())
    }
}

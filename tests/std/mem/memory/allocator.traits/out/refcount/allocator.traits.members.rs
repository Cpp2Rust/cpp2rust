extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Alloc_Counted_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_Counted_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<Counted> {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<Counted>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        return <CxxAllocator<Counted> as Cpp17Allocator>::allocate(
            (a.as_pointer()).bind_lvalue(),
            (n),
        );
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<Counted>, mut n: usize) {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<Counted>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        <CxxAllocator<Counted> as Cpp17Allocator>::deallocate(
            (a.as_pointer()).bind_lvalue(),
            ((p).clone()),
            (n),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_Counted_ {
    fn default() -> Self {
        { Alloc_Counted_ { id: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Alloc_int_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<i32>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        return <CxxAllocator<i32> as Cpp17Allocator>::allocate(
            (a.as_pointer()).bind_lvalue(),
            (n),
        );
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        let a: Value<CxxAllocator<i32>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
        let _dtor_a = std::mem::DropGuard::new(a.clone(), |__p| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
        });
        <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
            (a.as_pointer()).bind_lvalue(),
            ((p).clone()),
            (n),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Alloc_int_ {
    fn default() -> Self {
        { Alloc_int_ { id: 0 } }
    }
}
thread_local!(
    pub static defaults_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copies_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static destroyed_3: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
#[constructor(constructor_3, RvalueRef<Counted >)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(7);
        (*defaults_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Counted>>) {
        let other = other.as_pointer();
        field!(this, v).write(other.with(|__s| __s.v));
        (*copies_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<Counted>) {
        let other = other.as_pointer();
        field!(this, v).write(other.with(|__s| __s.v));
        field!(other, v).write(0);
        (*moves_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for Counted {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destroyed_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn reset_4() {
    defaults_0.with(|rc| {
        *rc.borrow_mut() = {
            copies_1.with(|rc| {
                *rc.borrow_mut() = {
                    moves_2.with(|rc| {
                        *rc.borrow_mut() = {
                            destroyed_3.with(|rc| *rc.borrow_mut() = 0);
                            destroyed_3.with(|rc| *rc.borrow())
                        }
                    });
                    moves_2.with(|rc| *rc.borrow())
                }
            });
            copies_1.with(|rc| *rc.borrow())
        }
    });
}
pub fn test_5() {
    ({ reset_4() });
    object!(v, (CxxVector<Counted, Alloc_Counted_>), |v| {
        Constructor::constructor((v.clone()), ((2_usize),))
    });
    assert!(
        (((defaults_0.with(|rc| *rc.borrow()) == 2) && (copies_1.with(|rc| *rc.borrow()) == 0))
            && (moves_2.with(|rc| *rc.borrow()) == 0))
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.v) == 7)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).with(|__s| __s.v)
                == 7))
    );
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (8_usize));
    ({ reset_4() });
    CxxVector::resize((v.as_pointer()).bind_lvalue(), (3_usize));
    assert!(
        (((defaults_0.with(|rc| *rc.borrow()) == 1) && (copies_1.with(|rc| *rc.borrow()) == 0))
            && (moves_2.with(|rc| *rc.borrow()) == 0))
    );
    object!(c, Counted::constructor_1());
    (*c.borrow_mut()).v = 5;
    ({ reset_4() });
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (c.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        (((defaults_0.with(|rc| *rc.borrow()) == 0) && (copies_1.with(|rc| *rc.borrow()) == 1))
            && (moves_2.with(|rc| *rc.borrow()) == 0))
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (3_usize)).with(|__s| __s.v) == 5)
            && ({ (*c.borrow()).v } == 5))
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        (c.as_pointer()).bind_rvalue(),
    );
    assert!(
        (((defaults_0.with(|rc| *rc.borrow()) == 0) && (copies_1.with(|rc| *rc.borrow()) == 1))
            && (moves_2.with(|rc| *rc.borrow()) == 1))
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (4_usize)).with(|__s| __s.v) == 5)
            && ({ (*c.borrow()).v } == 0))
    );
}
pub fn test_6() {
    {
        object!(v, (CxxVector<Counted, Alloc_Counted_>), |v| {
            Constructor::constructor((v.clone()), ((3_usize),))
        });
        ({ reset_4() });
        CxxVector::pop_back((v.as_pointer()).bind_lvalue());
        assert!((destroyed_3.with(|rc| *rc.borrow()) == 1));
        CxxVector::resize((v.as_pointer()).bind_lvalue(), (1_usize));
        assert!((destroyed_3.with(|rc| *rc.borrow()) == 2));
    }
    assert!((destroyed_3.with(|rc| *rc.borrow()) == 3));
}
pub fn test_7() {
    let a: Value<Alloc_int_> = Rc::new(RefCell::new(<Alloc_int_>::default()));
    assert!(
        (<Alloc_int_ as AllocatorTraits>::max_size((a.as_pointer()).bind_lvalue_const())
            == (((-1_i32 as usize) as u64).wrapping_div((::std::mem::size_of::<i32>() as u64))
                as <Alloc_int_ as AllocatorTraits>::SizeType))
    );
}
pub fn test_8() {
    let a: Value<Alloc_int_> = Rc::new(RefCell::new(<Alloc_int_>::default()));
    (*a.borrow_mut()).id = 3;
    object!(b, (Alloc_int_), |b| {
        <Alloc_int_ as AllocatorTraits>::select_on_container_copy_construction(
            (b.clone()),
            (a.as_pointer()).bind_lvalue_const(),
        )
    });
    assert!(({ (*b.borrow()).id } == 3));
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        Constructor::constructor((v.clone()), ((a.as_pointer()).bind_lvalue_const(),))
    });
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        CopyConstructible::copy_constructor((u.clone()), (v.as_pointer()).bind_lvalue_const())
    });
    {
        temporary!(__tmp_0: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_0,
                CopyConstructible::copy_constructor(
                    (__tmp_0.as_pointer()),
                    CxxVector::get_allocator((u.as_pointer()).bind_lvalue_const())
                )
            )
            .with(|__s| __s.id)
                == 3)
        )
    };
    assert!(
        ((CxxVector::size((u.as_pointer()).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((u.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
    );
}
thread_local!(
    pub static allocator_constructed_9: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static allocator_destroyed_10: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct FullAlloc_int_ {
    #[offset(0)]
    pub id: i32,
}
impl FullAlloc_int_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        p.delete();
    }
    pub fn construct(this: LvalueRef<Self>, mut p: Ptr<i32>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        (*allocator_constructed_9.with(Value::clone).borrow_mut()).prefix_inc();
        p.write((value.read()));
    }
    pub fn destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        (*allocator_destroyed_10.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_pointer();
        return 100_usize;
    }
    pub fn select_on_container_copy_construction(this: LvalueRef<Const<Self>>) -> FullAlloc_int_ {
        let this = this.as_pointer();
        let mut a: FullAlloc_int_ = <FullAlloc_int_>::default();
        a.id = (this.with(|__s| __s.id) + 1);
        return a;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for FullAlloc_int_ {
    fn default() -> Self {
        { FullAlloc_int_ { id: 0 } }
    }
}
pub fn test_11() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (2_usize));
    allocator_constructed_9.with(|rc| *rc.borrow_mut() = 0);
    let x: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (x.as_pointer()).bind_lvalue_const(),
    );
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).read()) == 5));
    assert!((allocator_constructed_9.with(|rc| *rc.borrow()) == 1));
}
pub fn test_12() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    let x: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        (x.as_pointer()).bind_lvalue_const(),
    );
    allocator_destroyed_10.with(|rc| *rc.borrow_mut() = 0);
    CxxVector::pop_back((v.as_pointer()).bind_lvalue());
    assert!((allocator_destroyed_10.with(|rc| *rc.borrow()) == 1));
}
pub fn test_13() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    assert!((CxxVector::max_size((v.as_pointer()).bind_lvalue_const()) == 100_usize));
}
pub fn test_14() {
    object!(v, (CxxVector<i32, FullAlloc_int_>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    object!(u, (CxxVector<i32, FullAlloc_int_>), |u| {
        CopyConstructible::copy_constructor((u.clone()), (v.as_pointer()).bind_lvalue_const())
    });
    {
        temporary!(__tmp_1: Value<FullAlloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_1,
                CopyConstructible::copy_constructor(
                    (__tmp_1.as_pointer()),
                    CxxVector::get_allocator((u.as_pointer()).bind_lvalue_const())
                )
            )
            .with(|__s| __s.id)
                == 1)
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_11() });
    ({ test_12() });
    ({ test_13() });
    ({ test_14() });
    return 0;
}
impl HasDestroy<Counted> for Alloc_Counted_ {
    type Type = FalseType;
}
impl Cpp17Allocator for Alloc_Counted_ {
    type ValueType = Counted;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<Counted> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<Counted>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Cpp17Allocator for Alloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl HasDestroy<i32> for Alloc_int_ {
    type Type = FalseType;
}
impl HasDestroy<i32> for FullAlloc_int_ {
    type Type = TrueType;
}
impl Cpp17Allocator for FullAlloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn max_size(a: LvalueRef<Const<Self>>) -> usize {
        let a = a.as_pointer();
        ({ Self::max_size(LvalueRef::bind((a).clone())) })
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        __return
            .write(({ Self::select_on_container_copy_construction(LvalueRef::bind((a).clone())) }));
    }
}
impl HasConstruct<Counted, ()> for Alloc_Counted_ {
    type Type = FalseType;
}
impl HasConstruct<Counted, (RvalueRef<Counted>,)> for Alloc_Counted_ {
    type Type = FalseType;
}
impl HasConstruct<Counted, (LvalueRef<Const<Counted>>,)> for Alloc_Counted_ {
    type Type = FalseType;
}
impl HasConstruct<i32, (RvalueRef<i32>,)> for Alloc_int_ {
    type Type = FalseType;
}
impl HasConstruct<i32, (LvalueRef<Const<i32>>,)> for Alloc_int_ {
    type Type = FalseType;
}
impl Cpp17AllocatorDestroy<i32> for FullAlloc_int_ {
    fn destroy(a: LvalueRef<Self>, p: Ptr<i32>) {
        let a = a.as_pointer();
        &({ Self::destroy(LvalueRef::bind((a).clone()), (p).clone()) });
    }
}
impl HasConstruct<i32, (RvalueRef<i32>,)> for FullAlloc_int_ {
    type Type = TrueType;
}
impl HasConstruct<i32, (LvalueRef<Const<i32>>,)> for FullAlloc_int_ {
    type Type = TrueType;
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for FullAlloc_int_ {
    fn construct(a: LvalueRef<Self>, p: Ptr<i32>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for FullAlloc_int_ {
    fn construct(a: LvalueRef<Self>, p: Ptr<i32>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = defaults_0.with(|_| ());
    let _ = copies_1.with(|_| ());
    let _ = moves_2.with(|_| ());
    let _ = destroyed_3.with(|_| ());
    let _ = allocator_constructed_9.with(|_| ());
    let _ = allocator_destroyed_10.with(|_| ());
}

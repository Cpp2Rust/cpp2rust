extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static allocations_0: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static deallocations_1: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static next_id_2: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Alloc_int_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        (*allocations_0.with(Value::clone).borrow_mut())[(this.with(|__s| __s.id)) as usize]
            .prefix_inc();
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        (*deallocations_1.with(Value::clone).borrow_mut())[(this.with(|__s| __s.id)) as usize]
            .prefix_inc();
        p.delete();
    }
}
impl Default for Alloc_int_ {
    fn default() -> Self {
        {
            Alloc_int_ {
                id: next_id_2.with(|rc| *rc.borrow()),
            }
        }
    }
}
pub fn operator_eq_3(a: LvalueRef<Const<Alloc_int_>>, b: LvalueRef<Const<Alloc_int_>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn test_4() {
    next_id_2.with(|rc| *rc.borrow_mut() = 5);
    object!(t, (CxxVector<i32, Alloc_int_>), |t| Constructor::construct(
        (t.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (t.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_0: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct(
            (u.clone()),
            (
                (t.as_pointer()).bind_lvalue_const(),
                (temporary!(__tmp_0, Alloc_int_::constructor_2(__tmp_0.as_pointer(), 6)))
                    .bind_lvalue_const(),
            ),
        )
    });
    assert!(
        ((CxxVector::size((u.as_pointer()).bind_lvalue_const()) == 1_usize)
            && ((CxxVector::element((u.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
    );
    assert!(
        (({
            let __idx0 = (5) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    assert!(
        (({
            let __idx0 = (6) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn test_5() {
    next_id_2.with(|rc| *rc.borrow_mut() = 7);
    object!(rv, (CxxVector<i32, Alloc_int_>), |rv| {
        Constructor::construct((rv.clone()), ())
    });
    CxxVector::push_back_rvalue(
        (rv.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    let mut p: Ptr<i32> = CxxVector::data((rv.as_pointer()).bind_lvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_1: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct(
            (u.clone()),
            (
                (rv.as_pointer()).bind_rvalue(),
                (temporary!(__tmp_1, Alloc_int_::constructor_2(__tmp_1.as_pointer(), 7)))
                    .bind_lvalue_const(),
            ),
        )
    });
    assert!(({ CxxVector::data((u.as_pointer()).bind_lvalue()) } == { (p).clone() }));
    assert!(((CxxVector::element((u.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1));
    assert!(
        (({
            let __idx0 = (7) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn test_6() {
    next_id_2.with(|rc| *rc.borrow_mut() = 8);
    object!(rv, (CxxVector<i32, Alloc_int_>), |rv| {
        Constructor::construct((rv.clone()), ())
    });
    CxxVector::push_back_rvalue(
        (rv.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (rv.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    let mut p: Ptr<i32> = CxxVector::data((rv.as_pointer()).bind_lvalue());
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_2: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct(
            (u.clone()),
            (
                (rv.as_pointer()).bind_rvalue(),
                (temporary!(__tmp_2, Alloc_int_::constructor_2(__tmp_2.as_pointer(), 9)))
                    .bind_lvalue_const(),
            ),
        )
    });
    assert!(({ CxxVector::data((u.as_pointer()).bind_lvalue()) } != { (p).clone() }));
    assert!(
        (((CxxVector::size((u.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((CxxVector::element((u.as_pointer()).bind_lvalue(), (0_usize)).read()) == 1))
            && ((CxxVector::element((u.as_pointer()).bind_lvalue(), (1_usize)).read()) == 2))
    );
    assert!(
        (({
            let __idx0 = (8) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (9) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn test_7() {
    next_id_2.with(|rc| *rc.borrow_mut() = 1);
    object!(a, (CxxVector<i32, Alloc_int_>), |a| Constructor::construct(
        (a.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    next_id_2.with(|rc| *rc.borrow_mut() = 2);
    object!(b, (CxxVector<i32, Alloc_int_>), |b| Constructor::construct(
        (b.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    let mut p: Ptr<i32> = CxxVector::data((b.as_pointer()).bind_lvalue());
    MoveAssignable::move_assign(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ CxxVector::data((a.as_pointer()).bind_lvalue()) } != { (p).clone() }));
    assert!((CxxVector::size((a.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        (((CxxVector::element((a.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2)
            && ((CxxVector::element((a.as_pointer()).bind_lvalue(), (1_usize)).read()) == 3))
    );
    assert!(
        (({
            let __idx0 = (1) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (1) as usize;
            deallocations_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    assert!(
        (({
            let __idx0 = (2) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (2) as usize;
            deallocations_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn test_8() {
    next_id_2.with(|rc| *rc.borrow_mut() = 3);
    object!(a, (CxxVector<i32, Alloc_int_>), |a| Constructor::construct(
        (a.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    object!(b, (CxxVector<i32, Alloc_int_>), |b| Constructor::construct(
        (b.clone()),
        ()
    ));
    CxxVector::push_back_rvalue(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    let mut p: Ptr<i32> = CxxVector::data((b.as_pointer()).bind_lvalue());
    MoveAssignable::move_assign(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ CxxVector::data((a.as_pointer()).bind_lvalue()) } == { (p).clone() }));
    assert!(((CxxVector::element((a.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2));
    assert!(
        (({
            let __idx0 = (3) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (3) as usize;
            deallocations_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
thread_local!(
    pub static always_equal_allocations_9: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    #[offset(0)]
    pub id: i32,
}
impl p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        (*always_equal_allocations_9.with(Value::clone).borrow_mut()).prefix_inc();
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        p.delete();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    fn default() -> Self {
        { p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ { id: 0 } }
    }
}
pub fn operator_eq_10(
    _a0: LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
    _a1: LvalueRef<Const<p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>>,
) -> bool {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.as_pointer();
    return true;
}
pub fn test_11() {
    object!(
        a,
        (CxxVector<i32, p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>),
        |a| Constructor::construct((a.clone()), ())
    );
    CxxVector::push_back_rvalue(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    object!(
        b,
        (CxxVector<i32, p90_move_assignment_always_equal_AlwaysEqualAlloc_int_>),
        |b| Constructor::construct((b.clone()), ())
    );
    CxxVector::push_back_rvalue(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    let mut p: Ptr<i32> = CxxVector::data((b.as_pointer()).bind_lvalue());
    MoveAssignable::move_assign(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ CxxVector::data((a.as_pointer()).bind_lvalue()) } == { (p).clone() }));
    assert!(((CxxVector::element((a.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2));
    assert!((always_equal_allocations_9.with(|rc| *rc.borrow()) == 2));
}
thread_local!(
    pub static empty_allocations_12: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p91_move_assignment_empty_allocator_EmptyAlloc_int_ {}
impl p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        (*empty_allocations_12.with(Value::clone).borrow_mut()).prefix_inc();
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        p.delete();
    }
}
pub fn operator_eq_13(
    _a0: LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
    _a1: LvalueRef<Const<p91_move_assignment_empty_allocator_EmptyAlloc_int_>>,
) -> bool {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.as_pointer();
    return true;
}
pub fn test_14() {
    object!(
        a,
        (CxxVector<i32, p91_move_assignment_empty_allocator_EmptyAlloc_int_>),
        |a| Constructor::construct((a.clone()), ())
    );
    CxxVector::push_back_rvalue(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    object!(
        b,
        (CxxVector<i32, p91_move_assignment_empty_allocator_EmptyAlloc_int_>),
        |b| Constructor::construct((b.clone()), ())
    );
    CxxVector::push_back_rvalue(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    let mut p: Ptr<i32> = CxxVector::data((b.as_pointer()).bind_lvalue());
    MoveAssignable::move_assign(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ CxxVector::data((a.as_pointer()).bind_lvalue()) } == { (p).clone() }));
    assert!(((CxxVector::element((a.as_pointer()).bind_lvalue(), (0_usize)).read()) == 2));
    assert!((empty_allocations_12.with(|rc| *rc.borrow()) == 2));
}
pub fn test_15() {
    object!(u, (CxxVector<i32, Alloc_int_>), |u| {
        temporary!(__tmp_3: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct(
            (u.clone()),
            (
                (temporary!(__tmp_3, Alloc_int_::constructor_2(__tmp_3.as_pointer(), 7)))
                    .bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_4: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_4,
                Constructor::construct(
                    (__tmp_4.as_pointer()),
                    (CxxVector::get_allocator(
                        (u.as_pointer()).bind_lvalue_const()
                    ),)
                )
            )
            .with(|__s| __s.id)
                == 7)
        )
    };
    {
        temporary!(__tmp_5: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<Alloc_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_5,
                    Constructor::construct(
                        (__tmp_5.as_pointer()),
                        (CxxVector::get_allocator(
                            (u.as_pointer()).bind_lvalue_const()
                        ),)
                    )
                );
                temporary!(__tmp_6, Alloc_int_::constructor_2(__tmp_6.as_pointer(), 7));
                operator_eq_3(
                    LvalueRef::bind(__tmp_5.as_pointer()),
                    LvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_4() });
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_11() });
    ({ test_14() });
    ({ test_15() });
    return 0;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Alloc_int_ {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write(({ operator_eq_3(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ operator_eq_10(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for p91_move_assignment_empty_allocator_EmptyAlloc_int_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ operator_eq_13(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Cpp17AllocatorDestroy<i32> for Alloc_int_ {}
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
impl Constructor<()> for Alloc_int_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for Alloc_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for Alloc_int_ {
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Alloc_int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17AllocatorDestroy<i32> for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {}
impl Cpp17Allocator for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Constructor<()> for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)>
    for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_
{
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Cpp17AllocatorDestroy<i32> for p91_move_assignment_empty_allocator_EmptyAlloc_int_ {}
impl Cpp17Allocator for p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = TrueType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<i32> {
        let a = a.as_pointer();
        ({ Self::allocate(LvalueRef::bind((a).clone()), n) })
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<i32>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
}
impl Constructor<()> for p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)>
    for p91_move_assignment_empty_allocator_EmptyAlloc_int_
{
    fn construct_at(__return: Ptr<i32>, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write((args.read()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Alloc_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for p91_move_assignment_empty_allocator_EmptyAlloc_int_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p90_move_assignment_always_equal_AlwaysEqualAlloc_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p91_move_assignment_empty_allocator_EmptyAlloc_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = allocations_0.with(|_| ());
    let _ = deallocations_1.with(|_| ());
    let _ = next_id_2.with(|_| ());
    let _ = always_equal_allocations_9.with(|_| ());
    let _ = empty_allocations_12.with(|_| ());
}

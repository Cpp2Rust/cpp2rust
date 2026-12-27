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
pub struct Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__
{
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { pub fn constructor_1 ( this: Ptr<Self> , ) { this.write(<Self as Default>::default()); } pub fn allocate ( this: LvalueRef<Self> , mut n : usize , ) -> Ptr< i32 > { let this = this.as_pointer(); (*allocations_0.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
return Ptr::alloc_array((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) ;
} pub fn deallocate ( this: LvalueRef<Self> , mut p : Ptr< i32 > , mut n : usize , ) { let this = this.as_pointer(); (*deallocations_1.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
p .delete() ;
} }
impl Default for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn default() -> Self { { Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { id : next_id_2 .with(|rc| *rc.borrow()) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__
{
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { pub fn constructor_1 ( this: Ptr<Self> , ) { this.write(<Self as Default>::default()); } pub fn allocate ( this: LvalueRef<Self> , mut n : usize , ) -> Ptr< i32 > { let this = this.as_pointer(); (*allocations_0.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
return Ptr::alloc_array((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) ;
} pub fn deallocate ( this: LvalueRef<Self> , mut p : Ptr< i32 > , mut n : usize , ) { let this = this.as_pointer(); (*deallocations_1.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
p .delete() ;
} }
impl Default for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn default() -> Self { { Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { id : next_id_2 .with(|rc| *rc.borrow()) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__
{
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { pub fn constructor_1 ( this: Ptr<Self> , ) { this.write(<Self as Default>::default()); } pub fn allocate ( this: LvalueRef<Self> , mut n : usize , ) -> Ptr< i32 > { let this = this.as_pointer(); (*allocations_0.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
return Ptr::alloc_array((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) ;
} pub fn deallocate ( this: LvalueRef<Self> , mut p : Ptr< i32 > , mut n : usize , ) { let this = this.as_pointer(); (*deallocations_1.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
p .delete() ;
} }
impl Default for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { fn default() -> Self { { Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { id : next_id_2 .with(|rc| *rc.borrow()) , } } } }
pub fn operator_eq_3(
    a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>,
    b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn operator_eq_4(
    a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>,
    b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn operator_eq_5(
    a: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >>,
    b: LvalueRef<Const<Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn test_6() {
    next_id_2.with(|rc| *rc.borrow_mut() = 1);
    {
        object!(mut v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| CxxVector::construct((v), ()) );
        CxxVector::reserve((&mut v), (4_usize));
        CxxVector::push_back(
            (&mut v),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
        );
        CxxVector::push_back(
            (&mut v),
            ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
        );
        CxxVector::push_back(
            (&mut v),
            ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
        );
        assert!(
            (({
                let __idx0 = (1) as usize;
                allocations_0.with(|rc| rc.borrow()[__idx0])
            }) == 1)
        );
        assert!(
            (({
                let __idx0 = (1) as usize;
                deallocations_1.with(|rc| rc.borrow()[__idx0])
            }) == 0)
        );
    }
    assert!(
        (({
            let __idx0 = (1) as usize;
            deallocations_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn test_7() {
    next_id_2.with(|rc| *rc.borrow_mut() = 2);
    object!(v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| CxxVector::construct((v.clone()), ()) );
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    next_id_2.with(|rc| *rc.borrow_mut() = 3);
    object!(mut w, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |w| CxxVector::construct((w), ((v .as_pointer() ).bind_lvalue_const(),)) );
    assert!((((w).element((0_usize)).read()) == 1));
    assert!(
        (({
            let __idx0 = (2) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (3) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 0)
    );
}
pub fn test_8() {
    next_id_2.with(|rc| *rc.borrow_mut() = 4);
    object!(v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| CxxVector::construct((v.clone()), ()) );
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    next_id_2.with(|rc| *rc.borrow_mut() = 5);
    object!(mut w, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |w| CxxVector::construct((w), ((v .as_pointer() ).bind_rvalue(),)) );
    assert!(
        (({
            let __idx0 = (4) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    CxxVector::push_back(
        (&mut w),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    assert!(((((w).element((0_usize)).read()) == 1) && (((w).element((1_usize)).read()) == 2)));
    assert!(
        (({
            let __idx0 = (4) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (5) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 0)
    );
}
pub fn test_9() {
    next_id_2.with(|rc| *rc.borrow_mut() = 6);
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |a| CxxVector::construct((a.clone()), ()) );
    CxxVector::push_back(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    next_id_2.with(|rc| *rc.borrow_mut() = 7);
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |b| CxxVector::construct((b.clone()), ()) );
    CxxVector::push_back(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    CopyAssignable::copy_assign(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(
        (((({ (*a.borrow()).element((0_usize)) }).read()) == 2)
            && ((({ (*a.borrow()).element((1_usize)) }).read()) == 3))
    );
    assert!(
        (({
            let __idx0 = (6) as usize;
            deallocations_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    assert!(
        (({
            let __idx0 = (6) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    assert!(
        (({
            let __idx0 = (7) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 3)
    );
}
pub fn test_10() {
    next_id_2.with(|rc| *rc.borrow_mut() = 8);
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |a| CxxVector::construct((a.clone()), ()) );
    CxxVector::push_back(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    next_id_2.with(|rc| *rc.borrow_mut() = 9);
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |b| CxxVector::construct((b.clone()), ()) );
    CxxVector::push_back(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    CopyAssignable::copy_assign(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue_const(),
    )
    .as_pointer();
    assert!(
        (((({ (*a.borrow()).element((0_usize)) }).read()) == 2)
            && ((({ (*a.borrow()).element((1_usize)) }).read()) == 3))
    );
    assert!(
        (({
            let __idx0 = (8) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (8) as usize;
            deallocations_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    assert!(
        (({
            let __idx0 = (9) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
}
pub fn test_11() {
    next_id_2.with(|rc| *rc.borrow_mut() = 10);
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__> ), |a| CxxVector::construct((a.clone()), ()) );
    CxxVector::push_back(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(1))).as_pointer()).bind_rvalue(),
    );
    next_id_2.with(|rc| *rc.borrow_mut() = 11);
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__> ), |b| CxxVector::construct((b.clone()), ()) );
    CxxVector::push_back(
        (b.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(2))).as_pointer()).bind_rvalue(),
    );
    let mut p: Ptr<i32> = ({ (*b.borrow()).data() });
    MoveAssignable::move_assign(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_rvalue(),
    )
    .as_pointer();
    assert!(({ ({ (*a.borrow()).data() }) } == { (p).clone() }));
    assert!(((({ (*a.borrow()).element((0_usize)) }).read()) == 2));
    assert!(
        (({
            let __idx0 = (10) as usize;
            deallocations_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    CxxVector::push_back(
        (a.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(3))).as_pointer()).bind_rvalue(),
    );
    assert!(
        (((({ (*a.borrow()).element((0_usize)) }).read()) == 2)
            && ((({ (*a.borrow()).element((1_usize)) }).read()) == 3))
    );
    assert!(
        (({
            let __idx0 = (10) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    assert!(
        (({
            let __idx0 = (11) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
}
pub fn test_12() {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((Indirection::indirection(
                (temporary!(__tmp_0 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const()
            ))
            .const_cast()
            .read())
                == 1)
        )
    };
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (Cpp17EqualityComparable::is_equal(
                (temporary!(__tmp_1, {
                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                    Addition::addition(
                        (__tmp_1.as_pointer()),
                        (temporary!(__tmp_2 = Rc::new(RefCell::new((v).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                }))
                .bind_lvalue_const(),
                ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_lvalue_const()
            ))
        )
    };
    object!(mut empty, (CxxVector<i32>), |empty| CxxVector::construct(
        (empty),
        ()
    ));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            ((Rc::new(RefCell::new((empty).begin()))).as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((empty).end()))).as_pointer()).bind_lvalue_const()
        ))
    );
}
pub fn test_13() {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!(
        ({ (CxxVector::max_size((v.as_pointer()).bind_lvalue_const()) >= (*v.borrow()).size()) })
    );
    {
        temporary!(__tmp_3: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (CxxVector::max_size((v.as_pointer()).bind_lvalue_const())
                == CxxVector::max_size(
                    (temporary!(__tmp_3, CxxVector::construct((__tmp_3.as_pointer()), ())))
                        .bind_lvalue_const()
                ))
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_6() });
    ({ test_7() });
    ({ test_8() });
    ({ test_9() });
    ({ test_10() });
    ({ test_11() });
    ({ test_12() });
    ({ test_13() });
    return 0;
}
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_3 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_4 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_5 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl Cpp17AllocatorDestroy<i32 > for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { }
impl Cpp17Allocator for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { type ValueType = i32 ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; fn allocate ( a: LvalueRef<Self >, n: usize , ) -> Ptr< i32 > { let a = a.as_pointer(); ( { Self :: allocate ( LvalueRef::bind((a ).clone()) , n , ) } ) } fn deallocate ( a: LvalueRef<Self >, p: Ptr< i32 > , n: usize , ) { let a = a.as_pointer(); & ( ( { Self :: deallocate ( LvalueRef::bind((a ).clone()) , (p ).clone() , n , ) } ) ) ;
} }
impl Constructor<()> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Cpp17AllocatorConstruct<i32 , (RvalueRef<i32 >,)> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct_at ( __return: Ptr< i32 > , a: LvalueRef<Self >, __args: (RvalueRef<i32 >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); __return .write ( (args.read()) ) ;
} }
impl Cpp17AllocatorConstruct<i32 , (LvalueRef<Const<i32 >>,)> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct_at ( __return: Ptr< i32 > , a: LvalueRef<Self >, __args: (LvalueRef<Const<i32 >>,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.const_cast(); __return .write ( (args.read()) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Cpp17AllocatorDestroy<i32 > for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { }
impl Cpp17Allocator for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { type ValueType = i32 ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = TrueType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; fn allocate ( a: LvalueRef<Self >, n: usize , ) -> Ptr< i32 > { let a = a.as_pointer(); ( { Self :: allocate ( LvalueRef::bind((a ).clone()) , n , ) } ) } fn deallocate ( a: LvalueRef<Self >, p: Ptr< i32 > , n: usize , ) { let a = a.as_pointer(); & ( ( { Self :: deallocate ( LvalueRef::bind((a ).clone()) , (p ).clone() , n , ) } ) ) ;
} }
impl Constructor<()> for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Cpp17AllocatorConstruct<i32 , (RvalueRef<i32 >,)> for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct_at ( __return: Ptr< i32 > , a: LvalueRef<Self >, __args: (RvalueRef<i32 >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); __return .write ( (args.read()) ) ;
} }
impl Cpp17AllocatorConstruct<i32 , (LvalueRef<Const<i32 >>,)> for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct_at ( __return: Ptr< i32 > , a: LvalueRef<Self >, __args: (LvalueRef<Const<i32 >>,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.const_cast(); __return .write ( (args.read()) ) ;
} }
impl Cpp17AllocatorDestroy<i32 > for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { }
impl Cpp17Allocator for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { type ValueType = i32 ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = TrueType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; fn allocate ( a: LvalueRef<Self >, n: usize , ) -> Ptr< i32 > { let a = a.as_pointer(); ( { Self :: allocate ( LvalueRef::bind((a ).clone()) , n , ) } ) } fn deallocate ( a: LvalueRef<Self >, p: Ptr< i32 > , n: usize , ) { let a = a.as_pointer(); & ( ( { Self :: deallocate ( LvalueRef::bind((a ).clone()) , (p ).clone() , n , ) } ) ) ;
} }
impl Constructor<()> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Cpp17AllocatorConstruct<i32 , (RvalueRef<i32 >,)> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { fn construct_at ( __return: Ptr< i32 > , a: LvalueRef<Self >, __args: (RvalueRef<i32 >,) ) { let (args,) = __args; let a = a.as_pointer(); let args = args.as_pointer(); __return .write ( (args.read()) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
pub fn __cpp2rust_init_globals() {
    let _ = allocations_0.with(|_| ());
    let _ = deallocations_1.with(|_| ());
    let _ = next_id_2.with(|_| ());
}

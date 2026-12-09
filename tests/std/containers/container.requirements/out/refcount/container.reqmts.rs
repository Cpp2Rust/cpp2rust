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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__
{
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { pub fn constructor_1 ( this: Ptr<Self> , ) { this.write(<Self as Default>::default()); } pub fn allocate ( this: Ptr<Self> , mut n : usize , ) -> Ptr< i32 > { (*allocations_0.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
return Ptr::alloc_array((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) ;
} pub fn deallocate ( this: Ptr<Self> , mut p : Ptr< i32 > , mut n : usize , ) { (*deallocations_1.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
p .delete() ;
} }
comparisons!( Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ , is_equal = |__lhs, __rhs| { ( { operator_eq_3 ( (__lhs ).clone() , (__rhs ).clone() , ) } ) } , is_not_equal = |__lhs, __rhs| { ! ( ( { operator_eq_3 ( (__lhs ).clone() , (__rhs ).clone() , ) } ) ) } , ) ;
impl Default for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn default() -> Self { { Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ { id : next_id_2 .with(|rc| *rc.borrow()) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[propagate_on_container_copy_assignment]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__
{
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { pub fn constructor_1 ( this: Ptr<Self> , ) { this.write(<Self as Default>::default()); } pub fn allocate ( this: Ptr<Self> , mut n : usize , ) -> Ptr< i32 > { (*allocations_0.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
return Ptr::alloc_array((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) ;
} pub fn deallocate ( this: Ptr<Self> , mut p : Ptr< i32 > , mut n : usize , ) { (*deallocations_1.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
p .delete() ;
} }
comparisons!( Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ , is_equal = |__lhs, __rhs| { ( { operator_eq_4 ( (__lhs ).clone() , (__rhs ).clone() , ) } ) } , is_not_equal = |__lhs, __rhs| { ! ( ( { operator_eq_4 ( (__lhs ).clone() , (__rhs ).clone() , ) } ) ) } , ) ;
impl Default for Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { fn default() -> Self { { Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ { id : next_id_2 .with(|rc| *rc.borrow()) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[propagate_on_container_move_assignment]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__
{
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { pub fn constructor_1 ( this: Ptr<Self> , ) { this.write(<Self as Default>::default()); } pub fn allocate ( this: Ptr<Self> , mut n : usize , ) -> Ptr< i32 > { (*allocations_0.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
return Ptr::alloc_array((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) ;
} pub fn deallocate ( this: Ptr<Self> , mut p : Ptr< i32 > , mut n : usize , ) { (*deallocations_1.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
p .delete() ;
} }
comparisons!( Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ , is_equal = |__lhs, __rhs| { ( { operator_eq_5 ( (__lhs ).clone() , (__rhs ).clone() , ) } ) } , is_not_equal = |__lhs, __rhs| { ! ( ( { operator_eq_5 ( (__lhs ).clone() , (__rhs ).clone() , ) } ) ) } , ) ;
impl Default for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { fn default() -> Self { { Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ { id : next_id_2 .with(|rc| *rc.borrow()) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Cpp17Allocator)]
#[value_type(i32)]
#[propagate_on_container_swap]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__
{
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__ { pub fn constructor_1 ( this: Ptr<Self> , ) { this.write(<Self as Default>::default()); } pub fn allocate ( this: Ptr<Self> , mut n : usize , ) -> Ptr< i32 > { (*allocations_0.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
return Ptr::alloc_array((0..n ).map(|_| 0_i32).collect::<Box<[i32 ]>>()) ;
} pub fn deallocate ( this: Ptr<Self> , mut p : Ptr< i32 > , mut n : usize , ) { (*deallocations_1.with(Value::clone).borrow_mut()) [(this .with(|__s| __s . id ) ) as usize] . prefix_inc () ;
p .delete() ;
} }
comparisons!( Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__ , is_equal = |__lhs, __rhs| { ( { operator_eq_6 ( (__lhs ).clone() , (__rhs ).clone() , ) } ) } , is_not_equal = |__lhs, __rhs| { ! ( ( { operator_eq_6 ( (__lhs ).clone() , (__rhs ).clone() , ) } ) ) } , ) ;
impl Default for Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__ { fn default() -> Self { { Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__ { id : next_id_2 .with(|rc| *rc.borrow()) , } } } }
pub fn operator_eq_4(
    a : Ptr< Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >,
    b : Ptr< Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__ >,
) -> bool {
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn operator_eq_3(
    a : Ptr< Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >,
    b : Ptr< Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__ >,
) -> bool {
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn operator_eq_6(
    a : Ptr< Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__ >,
    b : Ptr< Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__ >,
) -> bool {
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn operator_eq_5(
    a : Ptr< Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >,
    b : Ptr< Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__ >,
) -> bool {
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn test_7() {
    next_id_2.with(|rc| *rc.borrow_mut() = 1);
    {
        object!(v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| DefaultConstructible::default_constructor((v.clone())) );
        CxxVector::reserve((v.as_pointer()).bind_lvalue(), 4_usize);
        ({
            let __tmp_0: Value<i32> = Rc::new(RefCell::new(1));
            CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                (__tmp_0.as_pointer()).bind_rvalue(),
            )
        });
        ({
            let __tmp_1: Value<i32> = Rc::new(RefCell::new(2));
            CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                (__tmp_1.as_pointer()).bind_rvalue(),
            )
        });
        ({
            let __tmp_2: Value<i32> = Rc::new(RefCell::new(3));
            CxxVector::push_back_rvalue(
                (v.as_pointer()).bind_lvalue(),
                (__tmp_2.as_pointer()).bind_rvalue(),
            )
        });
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
pub fn test_8() {
    next_id_2.with(|rc| *rc.borrow_mut() = 2);
    object!(v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| DefaultConstructible::default_constructor((v.clone())) );
    ({
        let __tmp_3: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_3.as_pointer()).bind_rvalue(),
        )
    });
    next_id_2.with(|rc| *rc.borrow_mut() = 3);
    object!(w, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |w| CopyConstructible::copy_constructor((w.clone()), (v .as_pointer() ).bind_lvalue_const()) );
    assert!(((CxxVector::element((w.as_pointer()).bind_lvalue(), 0_usize).read()) == 1));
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
pub fn test_9() {
    next_id_2.with(|rc| *rc.borrow_mut() = 4);
    object!(v, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |v| DefaultConstructible::default_constructor((v.clone())) );
    ({
        let __tmp_4: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_4.as_pointer()).bind_rvalue(),
        )
    });
    next_id_2.with(|rc| *rc.borrow_mut() = 5);
    object!(w, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |w| MoveConstructible::move_constructor((w.clone()), (v .as_pointer() ).bind_rvalue()) );
    assert!(
        (({
            let __idx0 = (4) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    ({
        let __tmp_5: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (w.as_pointer()).bind_lvalue(),
            (__tmp_5.as_pointer()).bind_rvalue(),
        )
    });
    assert!(
        ((CxxVector::element((w.as_pointer()).bind_lvalue(), 0_usize).read()) == 1)
            && ((CxxVector::element((w.as_pointer()).bind_lvalue(), 1_usize).read()) == 2)
    );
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
pub fn test_10() {
    next_id_2.with(|rc| *rc.borrow_mut() = 6);
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |a| DefaultConstructible::default_constructor((a.clone())) );
    ({
        let __tmp_6: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (a.as_pointer()).bind_lvalue(),
            (__tmp_6.as_pointer()).bind_rvalue(),
        )
    });
    next_id_2.with(|rc| *rc.borrow_mut() = 7);
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__true___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |b| DefaultConstructible::default_constructor((b.clone())) );
    ({
        let __tmp_7: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (b.as_pointer()).bind_lvalue(),
            (__tmp_7.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_8: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (b.as_pointer()).bind_lvalue(),
            (__tmp_8.as_pointer()).bind_rvalue(),
        )
    });
    CopyAssignable::copy_assign(
        (a.as_pointer()).bind_lvalue().as_pointer(),
        (b.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        ((CxxVector::element((a.as_pointer()).bind_lvalue(), 0_usize).read()) == 2)
            && ((CxxVector::element((a.as_pointer()).bind_lvalue(), 1_usize).read()) == 3)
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
pub fn test_11() {
    next_id_2.with(|rc| *rc.borrow_mut() = 8);
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |a| DefaultConstructible::default_constructor((a.clone())) );
    ({
        let __tmp_9: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (a.as_pointer()).bind_lvalue(),
            (__tmp_9.as_pointer()).bind_rvalue(),
        )
    });
    next_id_2.with(|rc| *rc.borrow_mut() = 9);
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__false__> ), |b| DefaultConstructible::default_constructor((b.clone())) );
    ({
        let __tmp_10: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (b.as_pointer()).bind_lvalue(),
            (__tmp_10.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_11: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (b.as_pointer()).bind_lvalue(),
            (__tmp_11.as_pointer()).bind_rvalue(),
        )
    });
    CopyAssignable::copy_assign(
        (a.as_pointer()).bind_lvalue().as_pointer(),
        (b.as_pointer()).bind_lvalue_const(),
    );
    assert!(
        ((CxxVector::element((a.as_pointer()).bind_lvalue(), 0_usize).read()) == 2)
            && ((CxxVector::element((a.as_pointer()).bind_lvalue(), 1_usize).read()) == 3)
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
pub fn test_12() {
    next_id_2.with(|rc| *rc.borrow_mut() = 10);
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__> ), |a| DefaultConstructible::default_constructor((a.clone())) );
    ({
        let __tmp_12: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (a.as_pointer()).bind_lvalue(),
            (__tmp_12.as_pointer()).bind_rvalue(),
        )
    });
    next_id_2.with(|rc| *rc.borrow_mut() = 11);
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__true___std_integral_constant_bool__false__> ), |b| DefaultConstructible::default_constructor((b.clone())) );
    ({
        let __tmp_13: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (b.as_pointer()).bind_lvalue(),
            (__tmp_13.as_pointer()).bind_rvalue(),
        )
    });
    let mut p: Ptr<i32> = CxxVector::data((b.as_pointer()).bind_lvalue());
    MoveAssignable::move_assign(
        (a.as_pointer()).bind_lvalue().as_pointer(),
        (b.as_pointer()).bind_rvalue(),
    );
    assert!(({ CxxVector::data((a.as_pointer()).bind_lvalue()) } == { (p).clone() }));
    assert!(((CxxVector::element((a.as_pointer()).bind_lvalue(), 0_usize).read()) == 2));
    assert!(
        (({
            let __idx0 = (10) as usize;
            deallocations_1.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
    ({
        let __tmp_14: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (a.as_pointer()).bind_lvalue(),
            (__tmp_14.as_pointer()).bind_rvalue(),
        )
    });
    assert!(
        ((CxxVector::element((a.as_pointer()).bind_lvalue(), 0_usize).read()) == 2)
            && ((CxxVector::element((a.as_pointer()).bind_lvalue(), 1_usize).read()) == 3)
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
pub fn test_13() {
    next_id_2.with(|rc| *rc.borrow_mut() = 12);
    object!(a, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__> ), |a| DefaultConstructible::default_constructor((a.clone())) );
    ({
        let __tmp_15: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (a.as_pointer()).bind_lvalue(),
            (__tmp_15.as_pointer()).bind_rvalue(),
        )
    });
    next_id_2.with(|rc| *rc.borrow_mut() = 13);
    object!(b, (CxxVector<i32, Alloc_int__std_integral_constant_bool__false___std_integral_constant_bool__false___std_integral_constant_bool__true__> ), |b| DefaultConstructible::default_constructor((b.clone())) );
    ({
        let __tmp_16: Value<i32> = Rc::new(RefCell::new(2));
        CxxVector::push_back_rvalue(
            (b.as_pointer()).bind_lvalue(),
            (__tmp_16.as_pointer()).bind_rvalue(),
        )
    });
    Swappable::swap(
        (a.as_pointer()).bind_lvalue(),
        (b.as_pointer()).bind_lvalue(),
    );
    ({
        let __tmp_17: Value<i32> = Rc::new(RefCell::new(3));
        CxxVector::push_back_rvalue(
            (a.as_pointer()).bind_lvalue(),
            (__tmp_17.as_pointer()).bind_rvalue(),
        )
    });
    ({
        let __tmp_18: Value<i32> = Rc::new(RefCell::new(4));
        CxxVector::push_back_rvalue(
            (b.as_pointer()).bind_lvalue(),
            (__tmp_18.as_pointer()).bind_rvalue(),
        )
    });
    assert!(
        ((CxxVector::element((a.as_pointer()).bind_lvalue(), 0_usize).read()) == 2)
            && ((CxxVector::element((a.as_pointer()).bind_lvalue(), 1_usize).read()) == 3)
    );
    assert!(
        ((CxxVector::element((b.as_pointer()).bind_lvalue(), 0_usize).read()) == 1)
            && ((CxxVector::element((b.as_pointer()).bind_lvalue(), 1_usize).read()) == 4)
    );
    assert!(
        (({
            let __idx0 = (12) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
    assert!(
        (({
            let __idx0 = (13) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 2)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_7() });
    ({ test_8() });
    ({ test_9() });
    ({ test_10() });
    ({ test_11() });
    ({ test_12() });
    ({ test_13() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = allocations_0.with(|_| ());
    let _ = deallocations_1.with(|_| ());
    let _ = next_id_2.with(|_| ());
}

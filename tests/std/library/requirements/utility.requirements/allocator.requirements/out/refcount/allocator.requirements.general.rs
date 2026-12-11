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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p16_rebind_member_Alloc_std_pair_const_int__int___rebind_std_pair_const_int__int__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Cpp17Allocator)]
#[value_type((Value<i32>, Value<i32>) )]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct p16_rebind_member_Alloc_std_pair_const_int__int__ {
    #[offset(0)]
    pub id: i32,
}
impl p16_rebind_member_Alloc_std_pair_const_int__int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<(Value<i32>, Value<i32>)> {
        return {
            temporary!(__tmp_0: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<i32>, Value<i32>)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_0 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
            .as_pointer()
        };
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<(Value<i32>, Value<i32>)>, mut n: usize) {
        <CxxAllocator<(Value<i32>, Value<i32>)> as Cpp17Allocator>::deallocate(
            ((Rc::new(RefCell::new(CxxAllocator::zero_init()))).as_pointer()).bind_lvalue(),
            Pointer::bind((p).clone()),
            n,
        );
    }
}
operators!(
    p16_rebind_member_Alloc_std_pair_const_int__int__,
    is_equal = |__lhs, __rhs| { ({ operator_eq_0((__lhs).clone(), (__rhs).clone(),) }) },
    is_not_equal = |__lhs, __rhs| { !({ operator_eq_0((__lhs).clone(), (__rhs).clone(),) }) },
);
impl Default for p16_rebind_member_Alloc_std_pair_const_int__int__ {
    fn default() -> Self {
        { p16_rebind_member_Alloc_std_pair_const_int__int__ { id: 0 } }
    }
}
pub fn operator_eq_0(
    a: Ptr<p16_rebind_member_Alloc_std_pair_const_int__int__>,
    b: Ptr<p16_rebind_member_Alloc_std_pair_const_int__int__>,
) -> bool {
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn test_1() {
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m =
        std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    let n: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_n =
        std::mem::DropGuard::new(n.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_2 = Rc::new(RefCell::new(1))),) {
            (__tmp_1,) => ({ (*m.borrow_mut()).subscript_move(__tmp_1, || 0_i32) }),
        }
        .write(2)
    };
    MoveAssignable::move_assign(
        (n.as_pointer()).bind_lvalue().as_pointer(),
        (m.as_pointer()).bind_rvalue(),
    );
    assert!(
        ((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_3,) => {
                ({ (*n.borrow_mut()).subscript_move(__tmp_3, || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(({ ((*n.borrow()).len() == 1_usize) }));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Cpp17Allocator)]
#[value_type((Value<i32>, Value<i32>) )]
#[is_always_equal]
#[byte_size(1)]
pub struct p18_rebind_to_container_node_Alloc_std_pair_const_int__int__ {}
impl p18_rebind_to_container_node_Alloc_std_pair_const_int__int__ {
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<(Value<i32>, Value<i32>)> {
        return {
            temporary!(__tmp_4: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<(Value<i32>, Value<i32>)> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_4 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
            .as_pointer()
        };
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<(Value<i32>, Value<i32>)>, mut n: usize) {
        <CxxAllocator<(Value<i32>, Value<i32>)> as Cpp17Allocator>::deallocate(
            ((Rc::new(RefCell::new(CxxAllocator::zero_init()))).as_pointer()).bind_lvalue(),
            Pointer::bind((p).clone()),
            n,
        );
    }
}
pub fn test_2() {
    let m: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m =
        std::mem::DropGuard::new(m.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_6 = Rc::new(RefCell::new(1))),) {
            (__tmp_5,) => ({ (*m.borrow_mut()).subscript_move(__tmp_5, || 0_i32) }),
        }
        .write(2)
    };
    assert!(
        ((match ((Rc::new(RefCell::new(1))).as_pointer(),) {
            (__tmp_7,) => {
                ({ (*m.borrow_mut()).subscript_move(__tmp_7, || 0_i32) })
            }
        }
        .read())
            == 2)
    );
    assert!(({ ((*m.borrow()).len() == 1_usize) }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}

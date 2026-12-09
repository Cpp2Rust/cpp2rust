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
        Rc::new(RefCell::new((0..8).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Cpp17Allocator,
)]
#[value_type(i32)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(4)]
pub struct Alloc_int_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut id: i32) {
        field!(this, id).write(id);
    }
    pub fn allocate(this: Ptr<Self>, mut n: usize) -> Ptr<i32> {
        (*allocations_0.with(Value::clone).borrow_mut())[(this.with(|__s| __s.id)) as usize]
            .prefix_inc();
        return Ptr::alloc_array((0..n).map(|_| 0_i32).collect::<Box<[i32]>>());
    }
    pub fn deallocate(this: Ptr<Self>, mut p: Ptr<i32>, mut _a1: usize) {
        p.delete();
    }
}
comparisons!(
    Alloc_int_,
    is_equal = |__lhs, __rhs| { ({ operator_eq_1((__lhs).clone(), (__rhs).clone(),) }) },
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable)]
#[byte_size(4)]
pub struct Alloc_int_ptr_ {
    #[offset(0)]
    pub id: i32,
}
impl Alloc_int_ptr_ {}
comparisons!(
    Alloc_int_ptr_,
    is_equal = |__lhs, __rhs| { ({ operator_eq_2((__lhs).clone(), (__rhs).clone(),) }) },
);
pub fn operator_eq_1(a: Ptr<Alloc_int_>, b: Ptr<Alloc_int_>) -> bool {
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn operator_eq_2(a: Ptr<Alloc_int_ptr_>, b: Ptr<Alloc_int_ptr_>) -> bool {
    return ({ a.with(|__s| __s.id) } == { b.with(|__s| __s.id) });
}
pub fn test_3() {
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let __tmp_0: Value<Alloc_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Constructor::constructor(
            (v.clone()),
            (({
                Alloc_int_::constructor_1(__tmp_0.as_pointer(), 1);
                __tmp_0.as_pointer()
            })
            .bind_lvalue_const(),),
        )
    });
    assert!(CxxVector::empty((v.as_pointer()).bind_lvalue_const()));
    assert!(
        (({
            let __idx0 = (1) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 0)
    );
    ({
        let __tmp_1: Value<i32> = Rc::new(RefCell::new(1));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (__tmp_1.as_pointer()).bind_rvalue(),
        )
    });
    assert!(((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 1));
    assert!(
        (({
            let __idx0 = (1) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn test_4() {
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let __tmp_2: Value<Alloc_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        CxxVector::constructor_count_allocator(
            (v.clone()),
            3_usize,
            ({
                Alloc_int_::constructor_1(__tmp_2.as_pointer(), 2);
                __tmp_2.as_pointer()
            })
            .bind_lvalue_const(),
        )
    });
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 0)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 0))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()) == 0)
    );
    assert!(
        (({
            let __idx0 = (2) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn test_5() {
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let __tmp_3: Value<Alloc_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Constructor::constructor(
            (v.clone()),
            (
                3_usize,
                (Rc::new(RefCell::new(5)).as_pointer()).bind_lvalue_const(),
                ({
                    Alloc_int_::constructor_1(__tmp_3.as_pointer(), 3);
                    __tmp_3.as_pointer()
                })
                .bind_lvalue_const(),
            ),
        )
    });
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 5)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 5))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()) == 5)
    );
    assert!(
        (({
            let __idx0 = (3) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn test_6() {
    let src: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3])));
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let __tmp_4: Value<Alloc_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            Constructor::constructor(
                (v.clone()),
                (({
                    Alloc_int_::constructor_1(__tmp_4.as_pointer(), 4);
                    __tmp_4.as_pointer()
                })
                .bind_lvalue_const(),),
            );
            CxxVector::insert_iterators(
                (v.clone()).bind_lvalue(),
                CxxVector::end((v.clone()).bind_lvalue()),
                src.decay(),
                src.decay().offset((3) as isize),
                |__dst, __src| {
                    let (__return, (__arg0,)) = (__dst, (__src,));
                    __return.write((__arg0.read()));
                },
            );
        }
    });
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 2))
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 2_usize).read()) == 3)
    );
    assert!(
        (({
            let __idx0 = (4) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) != 0)
    );
}
pub fn test_7() {
    object!(v, (CxxVector<i32, Alloc_int_>), |v| {
        let __tmp_5: Value<Alloc_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Constructor::constructor(
            (v.clone()),
            (
                (Rc::new(RefCell::new(CxxInitializerList::new([1, 2]))).as_pointer())
                    .bind_parameter_object(),
                ({
                    Alloc_int_::constructor_1(__tmp_5.as_pointer(), 5);
                    __tmp_5.as_pointer()
                })
                .bind_lvalue_const(),
            ),
        )
    });
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).read()) == 1)
            && ((CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).read()) == 2)
    );
    assert!(
        (({
            let __idx0 = (5) as usize;
            allocations_0.with(|rc| rc.borrow()[__idx0])
        }) == 1)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_3() });
    ({ test_4() });
    ({ test_5() });
    ({ test_6() });
    ({ test_7() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = allocations_0.with(|_| ());
}

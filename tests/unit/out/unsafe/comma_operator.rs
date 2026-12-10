#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
#[repr(C)]
#[derive(
    TypeTraits,
    CppRecord,
    DefaultInitializable,
    Memberwise,
    MoveConstructible,
    MoveAssignable,
    Swappable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Counted >>)]
pub struct Counted {
    pub value: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<Counted>>) {
        let other = (other.as_ptr() as *const Counted);
        (&raw mut (*this).value).write((((*other).value) + (100)));
    }
}
pub unsafe fn twice_0(v: *const i64) -> i64 {
    return ((*v) * (2_i64));
}
pub unsafe fn sum_1(p: *const Pair) -> i32 {
    return (((*p).first) + ((*p).second));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 1;
    let mut y: i32 = {
        x = 2;
        ((x) + (1))
    };
    assert!(((x) == (2)));
    assert!(((y) == (3)));
    let mut z: i32 = {
        {
            1;
            2
        };
        3
    };
    assert!(((z) == (3)));
    let mut counter: i32 = 0;
    let mut w: i32 = {
        {
            counter.postfix_inc();
            counter.postfix_inc()
        };
        counter
    };
    assert!(((counter) == (2)));
    assert!(((w) == (2)));
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    if {
        {
            a = 1;
            b = 2
        };
        (((a) + (b)) > (0))
    } {
        assert!(((a) == (1)));
        assert!(((b) == (2)));
    }
    object!(v1, CxxVector<i32>, |v1| {
        temporary!(__tmp_1: [ i32 ; 2] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (v1),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1, 2,]);
                            &mut __tmp_1
                        } as *const i32),
                        2
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    object!(
        v2,
        CxxVector<i32>,
        |v2| CopyConstructible::copy_constructor(
            (v2),
            ({
                a = 5;
                &mut v1
            })
            .bind_lvalue_const()
        )
    );
    {
        temporary!(__tmp_2: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_2 = 3);
                &mut __tmp_2
            })
            .bind_rvalue(),
        )
    };
    assert!(((a) == (5)));
    assert!(((CxxVector::size((&mut v1).bind_lvalue_const())) == (2_usize)));
    assert!(((CxxVector::size((&mut v2).bind_lvalue_const())) == (3_usize)));
    let mut p1: Pair = Pair {
        first: 1,
        second: 2,
    };
    let mut p2: Pair = {
        b = 6;
        p1
    };
    p2.first = 10;
    assert!(((p1.first) == (1)));
    assert!(((p2.first) == (10)));
    {
        temporary!(__tmp_3: i64 );
        assert!(
            (({
                temporary!(__tmp_3 = (a as i64));
                twice_0(&mut __tmp_3)
            }) == (10_i64))
        )
    };
    assert!(
        ((sum_1(
            &(*({
                a = 7;
                &mut p1
            })),
        )) == (3))
    );
    assert!(((a) == (7)));
    object!(c, Counted, |c| {
        a = 8;
        Counted::constructor_1(c, 4)
    });
    assert!(((a) == (8)));
    assert!(((c.value) == (4)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

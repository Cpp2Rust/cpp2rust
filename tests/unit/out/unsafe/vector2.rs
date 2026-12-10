#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn fn_0(v: *mut CxxVector<i32>, v3: ParameterObject<CxxVector<i32>>) {
    let v3 = (v3.as_ptr() as *mut CxxVector<i32>);
    {
        temporary!(__tmp_0: i32 );
        CxxVector::push_back_rvalue(
            (v).bind_lvalue(),
            ({
                temporary!(__tmp_0 = 20);
                &mut __tmp_0
            })
            .bind_rvalue(),
        )
    };
    let mut x: i32 = 0_i32;
    object!(v2, CxxVector<i32>, |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    let mut v4: *mut CxxVector<i32> = (v3);
    {
        temporary!(__tmp_1: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_1 = 0);
                &mut __tmp_1
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_2: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_2 = 1);
                &mut __tmp_2
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_3 = 3);
                &mut __tmp_3
            })
            .bind_rvalue(),
        )
    };
    x = (*CxxVector::element((v).bind_lvalue(), 2_usize));
    (*CxxVector::element((&mut v2).bind_lvalue(), 0_usize)) = 1;
    (*CxxVector::element((if true { (v3) } else { (v) }).bind_lvalue(), 0_usize)) = 7;
    {
        CopyAssignable::copy_assign((&mut v2).bind_lvalue().as_ptr(), (v).bind_lvalue_const());
        &mut *(&mut v2).bind_lvalue().as_ptr()
    };
    (*CxxVector::element((v4).bind_lvalue(), 1_usize)) = 13;
    assert!(((x) == (6)));
    assert!(((*CxxVector::front((v).bind_lvalue())) == (4)));
    assert!(((*CxxVector::element((v).bind_lvalue(), 1_usize)) == (5)));
    assert!(((*CxxVector::element((v).bind_lvalue(), 2_usize)) == (6)));
    assert!(((*CxxVector::back((v).bind_lvalue())) == (20)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 0_usize)) == (4)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 1_usize)) == (5)));
    assert!(((*CxxVector::element((&mut v2).bind_lvalue(), 2_usize)) == (6)));
    assert!(((*CxxVector::element((v3).bind_lvalue(), 0_usize)) == (7)));
    assert!(((*CxxVector::element((v3).bind_lvalue(), 1_usize)) == (13)));
    {
        temporary!(__tmp_4: i32 );
        CxxVector::push_back_rvalue(
            (v).bind_lvalue(),
            ({
                temporary!(__tmp_4 = 20);
                &mut __tmp_4
            })
            .bind_rvalue(),
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        DefaultConstructible::default_constructor((v))
    });
    object!(v2, CxxVector<i32>, |v2| {
        DefaultConstructible::default_constructor((v2))
    });
    {
        temporary!(__tmp_5: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_5 = 4);
                &mut __tmp_5
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_6: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_6 = 5);
                &mut __tmp_6
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_7: i32 );
        CxxVector::push_back_rvalue(
            (&mut v).bind_lvalue(),
            ({
                temporary!(__tmp_7 = 6);
                &mut __tmp_7
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_8: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_8 = 8);
                &mut __tmp_8
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_9: i32 );
        CxxVector::push_back_rvalue(
            (&mut v2).bind_lvalue(),
            ({
                temporary!(__tmp_9 = 9);
                &mut __tmp_9
            })
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_10: CxxVector<i32>  = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_10,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_10),
                    (&mut v2).bind_lvalue_const()
                )
            );
            fn_0(&mut v, ParameterObject::bind(&mut __tmp_10))
        })
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

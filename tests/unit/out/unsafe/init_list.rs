#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn f_0(list: ParameterObject<CxxInitializerList<i32>>) {
    let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub a: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Holder {
    pub p: Pair,
}
impl Holder {
    pub unsafe fn operator_assign_1(this: *mut Self, o: *mut Pair) -> *mut Holder {
        (*this).p = (*o);
        return &mut (*this);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).p).write(Pair { a: 0, b: 0 });
    }
}
pub unsafe fn sum_1(p: *const Pair) -> i32 {
    return (((*p).a) + ((*p).b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Seven {
    pub v: i32,
}
impl Seven {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Seven {
    fn default() -> Self {
        unsafe { Seven { v: 7 } }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i1: i32 = 3;
    let mut i2: i32 = 0_i32;
    let mut carr1: [i32; 2] = [1, 2];
    let mut carr2: [i32; 3] = [1, 0_i32, 0_i32];
    let mut arr: [i32; 3] = [1, 2, 3];
    object!(vec_, CxxVector<i32>, |vec_| {
        temporary!(__tmp_1: [ i32 ; 3] );
        temporary!(__tmp_0: CxxInitializerList<i32> );
        Constructor::constructor(
            (vec_),
            (({
                temporary!(
                    __tmp_0 = CxxInitializerList::new(
                        ({
                            temporary!(__tmp_1 = [1, 2, 3,]);
                            &mut __tmp_1
                        } as *const i32),
                        3
                    )
                );
                &mut __tmp_0
            })
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_3: [ i32 ; 4] );
        temporary!(__tmp_2: CxxInitializerList<i32> );
        ({
            temporary!(
                __tmp_2 = CxxInitializerList::new(
                    ({
                        temporary!(__tmp_3 = [1, 2, 3, 4,]);
                        &mut __tmp_3
                    } as *const i32),
                    4
                )
            );
            f_0(ParameterObject::bind(&mut __tmp_2))
        })
    };
    let mut p: Pair = Pair { a: 1, b: 2 };
    object!(h, Holder::constructor_1());
    Holder::operator_assign_1(&raw mut h, &mut p);
    assert!(((h.p.a) == (1)) && ((h.p.b) == (2)));
    assert!(((sum_1(&p,)) == (3)));
    let mut sevens: [Seven; 4] = [Seven { v: 7 }; 4];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                assert!(((sevens[(i) as usize].v) == (7)));
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

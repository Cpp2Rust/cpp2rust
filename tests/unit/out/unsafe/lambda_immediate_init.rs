#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn pick_0(mut x: i32) -> i32 {
    return x;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct S {
    pub j: i32,
    pub k: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        unsafe {
            S {
                j: 10,
                k: {
                    temporary!(__tmp_0: FnPtr<fn() -> i32 > );
                    (((*{
                        temporary!(
                            __tmp_0 = FnPtr::<fn() -> i32>::new(|| -> i32 {
                                unsafe {
                                    return 3;
                                }
                            })
                        );
                        &mut __tmp_0
                    })
                    .call())
                        + (1))
                },
            }
        }
    }
}
pub static mut g_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            temporary!(__tmp_1: FnPtr<fn() -> i32 > );
            (*{
                temporary!(
                    __tmp_1 = FnPtr::<fn() -> i32>::new(|| -> i32 {
                        unsafe {
                            let mut s: i32 = 0;
                            {
                                let mut i: i32 = 1;
                                'loop_: while ((i) <= (4)) {
                                    'for_body: {
                                        s += i;
                                    }
                                    i.postfix_inc();
                                }
                            }
                            return s;
                        }
                    })
                );
                &mut __tmp_1
            })
            .call()
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut g_1))
        });
        __static
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_2: FnPtr<fn() -> i32 > );
        assert!(
            ((pick_0(
                (*{
                    temporary!(
                        __tmp_2 = FnPtr::<fn() -> i32>::new(|| -> i32 {
                            unsafe {
                                return 237;
                            }
                        })
                    );
                    &mut __tmp_2
                })
                .call(),
            )) == (237))
        )
    };
    assert!(((pick_0(1,)) == (1)));
    let mut s: S = <S>::default();
    assert!(((s.k) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_1)) == (10)));
    let mut a: i32 = 2;
    let c: i32 = {
        temporary!(__tmp_3: FnPtr<fn() -> i32 > );
        (*{
            temporary!(
                __tmp_3 = lambda!(
                    {
                        let a: *mut i32 = &mut a;
                    },
                    || -> i32 {
                        (*a).postfix_inc();
                        return ((*a) * (10));
                    }
                )
            );
            &mut __tmp_3
        })
        .call()
    };
    assert!(((c) == (30)));
    assert!(((a) == (3)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const g_1);
}

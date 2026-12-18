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
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct Tracker {
    pub tag: i32,
}
impl Tracker {
    pub unsafe fn constructor_1(this: *mut Self, mut tag: i32) {
        (&raw mut (*this).tag).write(tag);
        libc::printf(c"construct %d\n".as_ptr() as *const libc::c_char, (tag));
    }
    pub unsafe fn touch(this: LvalueRef<Const<Self>>) {
        let this = (this.as_ptr() as *const Tracker);
        libc::printf(c"touch %d\n".as_ptr() as *const libc::c_char, ((*this).tag));
    }
}
impl Destructible for Tracker {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Tracker);
        libc::printf(
            c"destroy %d\n".as_ptr() as *const libc::c_char,
            ((*this).tag),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone,
    VaArg,
    CppRecord,
    DefaultInitializable,
    Memberwise,
    CopyConstructible,
    MoveConstructible,
    Swappable,
)]
#[memberwise(move_assign, copy_assign)]
pub struct HoldsTracker {
    pub member: Tracker,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct TriviallyDestructible {
    pub value: i32,
}
pub static mut global_0: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Tracker = {
            let mut __v: Tracker = ZeroInitialization::zero_init();
            Tracker::constructor_1(&raw mut __v, 1);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut global_0),
            ))
        });
        __static
    }
});
pub unsafe fn never_called_1() {
    Tracker::touch(LvalueRef::bind(
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut never_constructed_2)),
    ));
}
pub unsafe fn test_3() {
    Tracker::touch(LvalueRef::bind(
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)),
    ));
}
static mut never_constructed_2: std::cell::LazyCell<Tracker> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Tracker = {
                let mut __v: Tracker = ZeroInitialization::zero_init();
                Tracker::constructor_1(&raw mut __v, 100);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut never_constructed_2),
                ))
            });
            __static
        }
    });
pub unsafe fn local_static_during_global_init_4() -> LvalueRef<Const<Tracker>> {
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut during_init_5)));
}
pub static mut before_6: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Tracker = {
            let mut __v: Tracker = ZeroInitialization::zero_init();
            Tracker::constructor_1(&raw mut __v, 2);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut before_6),
            ))
        });
        __static
    }
});
pub static mut after_7: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Tracker = {
            let mut __v: Tracker = ZeroInitialization::zero_init();
            Tracker::constructor_1(
                &raw mut __v,
                (((*((local_static_during_global_init_4()).as_ptr() as *const Tracker)).tag) + (1)),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut after_7),
            ))
        });
        __static
    }
});
pub static mut holder_8: std::cell::LazyCell<HoldsTracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: HoldsTracker = {
            let mut __v: HoldsTracker = ZeroInitialization::zero_init();
            {
                Tracker::constructor_1(&raw mut (*&raw mut __v).member, 5);
            };
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut holder_8),
            ))
        });
        __static
    }
});
pub static mut trivial_9: std::cell::LazyCell<TriviallyDestructible> =
    std::cell::LazyCell::new(|| unsafe { TriviallyDestructible { value: 6 } });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_reverse_completion_order_WithStaticMember {}
pub static mut member_10: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Tracker = {
            let mut __v: Tracker = ZeroInitialization::zero_init();
            Tracker::constructor_1(&raw mut __v, 7);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut member_10),
            ))
        });
        __static
    }
});
pub static mut capturing_11: std::cell::LazyCell<FnPtr<fn() -> i32>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: FnPtr<fn() -> i32> = lambda!(
                {
                    let captured: Tracker = {
                        let mut __v: Tracker = ZeroInitialization::zero_init();
                        Tracker::constructor_1(&raw mut __v, 8);
                        __v
                    };
                },
                || -> i32 {
                    return captured.tag;
                }
            );
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut capturing_11),
                ))
            });
            __static
        }
    });
pub unsafe fn run_local_static_12() {
    Tracker::touch(LvalueRef::bind(
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut during_main_13)),
    ));
}
pub unsafe fn test_14() {
    run_local_static_12();
    run_local_static_12();
    Tracker::touch(LvalueRef::bind(
        &raw const (*((local_static_during_global_init_4()).as_ptr() as *const Tracker)),
    ));
    libc::printf(
        c"trivial %d\n".as_ptr() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut trivial_9)).value),
    );
    Tracker::touch(LvalueRef::bind(
        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut member_10)),
    ));
    libc::printf(
        c"captured %d\n".as_ptr() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut capturing_11)).call()),
    );
}
static mut during_init_5: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Tracker = {
            let mut __v: Tracker = ZeroInitialization::zero_init();
            Tracker::constructor_1(&raw mut __v, 3);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut during_init_5),
            ))
        });
        __static
    }
});
static mut during_main_13: std::cell::LazyCell<Tracker> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Tracker = {
            let mut __v: Tracker = ZeroInitialization::zero_init();
            Tracker::constructor_1(&raw mut __v, 9);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut during_main_13),
            ))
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
    test_3();
    test_14();
    libc::printf(c"return from main\n".as_ptr() as *const libc::c_char);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_0);
    std::cell::LazyCell::force(&*&raw const before_6);
    std::cell::LazyCell::force(&*&raw const after_7);
    std::cell::LazyCell::force(&*&raw const holder_8);
    std::cell::LazyCell::force(&*&raw const trivial_9);
    std::cell::LazyCell::force(&*&raw const member_10);
    std::cell::LazyCell::force(&*&raw const capturing_11);
}

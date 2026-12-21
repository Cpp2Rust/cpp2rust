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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct SafePointer {
    pub ptr: Option<Box<i32>>,
}
impl SafePointer {
    pub unsafe fn inc(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut SafePointer);
        (*((*this).ptr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
        .prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<SafePointer>) {
        let _a0 = (_a0.as_ptr() as *mut SafePointer);
        (&raw mut (*this).ptr).write(((*_a0).ptr).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ptr).write(None);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pair {
    pub x: i32,
    pub y: i32,
}
impl Pair {
    pub unsafe fn inc(this: LvalueRef<Self>, mut k: i32) {
        let this = (this.as_ptr() as *mut Pair);
        (*this).x += k;
        (*this).y += k;
    }
}
pub unsafe fn DoStuffWithSafePointer_0(safe_ptr: LvalueRef<Option<Box<SafePointer>>>) {
    let safe_ptr = (safe_ptr.as_ptr() as *mut Option<Box<SafePointer>>);
    let mut x1: Option<Box<i32>> = {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_0 = 0)),),
            );
            Some(__value)
        }
    };
    let _dtor_x1 = std::mem::DropGuard::new(&raw mut x1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut x2: Option<Box<i32>> = {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_1 = 0)),),
            );
            Some(__value)
        }
    };
    let _dtor_x2 = std::mem::DropGuard::new(&raw mut x2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(x2)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = 1;
    {
        (x1) = (x2).take();
    };
    let mut raw_ptr1: *mut i32 = (&mut (*(x1)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
        as *mut i32);
    (*raw_ptr1).prefix_inc();
    match (
        (&mut (*(*safe_ptr).as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const SafePointer as *mut SafePointer
        }))
        .ptr as *mut Option<Box<i32>>),
    ) {
        (__tmp_2,) => {
            (*__tmp_2) = (x1).take();
        }
    };
    SafePointer::inc(LvalueRef::bind(
        &raw mut (*(*safe_ptr).as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const SafePointer as *mut SafePointer
        })),
    ));
    SafePointer::inc(LvalueRef::bind(
        &raw mut (*(*safe_ptr).as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const SafePointer as *mut SafePointer
        })),
    ));
    let mut x3: Option<Box<i32>> = {
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_3 = 10)),),
            );
            Some(__value)
        }
    };
    let _dtor_x3 = std::mem::DropGuard::new(&raw mut x3, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut x4: Option<Box<i32>> = {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_4 = 20)),),
            );
            Some(__value)
        }
    };
    let _dtor_x4 = std::mem::DropGuard::new(&raw mut x4, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(x3)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) = ((*(x3)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
        + (*(x4)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)));
    {
        (x4) = (x3).take();
    };
    let mut raw_ptr2: *mut i32 = (&mut (*(x4)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
        as *mut i32);
    (*raw_ptr2) += 1;
    let mut pair: Option<Box<Pair>> = {
        temporary!(__tmp_5: Pair = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<Pair>::zero_init());
            <Pair as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<Pair>>::bind(temporary!(
                    __tmp_5 = Pair {
                        x: (*raw_ptr2),
                        y: 5,
                    }
                )),),
            );
            Some(__value)
        }
    };
    let _dtor_pair = std::mem::DropGuard::new(&raw mut pair, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    Pair::inc(
        LvalueRef::bind(
            &raw mut (*(pair)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Pair as *mut Pair)),
        ),
        10,
    );
    (*((*(*safe_ptr).as_deref().map_or(::std::ptr::null_mut(), |v| {
        v as *const SafePointer as *mut SafePointer
    }))
    .ptr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32)) =
        (((*((*(*safe_ptr).as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const SafePointer as *mut SafePointer
        }))
        .ptr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            + ((*(pair)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Pair as *mut Pair))
            .x))
            + ((*(pair)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Pair as *mut Pair))
            .y));
}
pub unsafe fn Consume_1(safe_ptr: ParameterObject<Option<Box<SafePointer>>>) -> i32 {
    let safe_ptr = (safe_ptr.as_ptr() as *mut Option<Box<SafePointer>>);
    let mut x: Option<Box<SafePointer>> = (*safe_ptr).take();
    let _dtor_x = std::mem::DropGuard::new(&raw mut x, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut p: Option<Box<Pair>> = Some(Box::from_raw(
        (Box::leak(Box::new(<Pair>::default())) as *mut Pair),
    ));
    let _dtor_p = std::mem::DropGuard::new(&raw mut p, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    return ((*((*(x).as_deref().map_or(::std::ptr::null_mut(), |v| {
        v as *const SafePointer as *mut SafePointer
    }))
    .ptr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
        + ((*(p)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Pair as *mut Pair))
        .x));
}
pub unsafe fn RndStuff_2() {
    let mut x1: Option<Box<[i32]>> = None;
    let _dtor_x1 = std::mem::DropGuard::new(&raw mut x1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut x2: Option<Box<[i32]>> = Some(Box::from_raw(
        (Box::leak((0..100_usize).map(|_| 0_i32).collect::<Box<[i32]>>())),
    ));
    let _dtor_x2 = std::mem::DropGuard::new(&raw mut x2, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                (*(x2)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((i as usize))) = 1;
            }
            i.prefix_inc();
        }
    }
    (x2) = Some(Box::from_raw(
        (Box::leak((0..200_usize).map(|_| 0_i32).collect::<Box<[i32]>>())),
    ));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (200)) {
            'for_body: {
                (*(x2)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((i as usize))) = 2;
            }
            i.prefix_inc();
        }
    }
    let mut p2: *mut i32 = (x2)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (200)) {
            'for_body: {
                assert!(((*p2.offset((i) as isize)) == (2)));
            }
            i.prefix_inc();
        }
    }
    let mut x3: Option<Box<[Pair]>> = Some(
        (0..(10_usize))
            .map(|_| <Pair>::default())
            .collect::<Box<[_]>>(),
    );
    let _dtor_x3 = std::mem::DropGuard::new(&raw mut x3, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                (*(x3)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Pair)
                    .add((i as usize))) = Pair { x: 1, y: 2 };
            }
            i.prefix_inc();
        }
    }
    let mut p3_0: *mut Pair = (x3)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                assert!((((*p3_0.offset((i) as isize)).x) == (1)));
                assert!((((*p3_0.offset((i) as isize)).y) == (2)));
                Pair::inc(
                    LvalueRef::bind(
                        &raw mut (*(x3)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Pair)
                            .add((i as usize))),
                    ),
                    10,
                );
                assert!((((*p3_0.offset((i) as isize)).x) == (11)));
                assert!((((*p3_0.offset((i) as isize)).y) == (12)));
            }
            i.prefix_inc();
        }
    }
    (x3) = Some(Box::from_raw(
        (Box::leak(
            (0..50_usize)
                .map(|_| <Pair>::default())
                .collect::<Box<[Pair]>>(),
        )),
    ));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (50)) {
            'for_body: {
                (*(x3)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Pair)
                    .add((i as usize))) = Pair {
                    x: -1_i32,
                    y: -2_i32,
                };
            }
            i.prefix_inc();
        }
    }
    let mut p3_1: *mut Pair = (x3)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    assert!(((p3_0) != (p3_1)));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (50)) {
            'for_body: {
                assert!((((*p3_1.offset((i) as isize)).x) == (-1_i32)));
                assert!((((*p3_1.offset((i) as isize)).y) == (-2_i32)));
                Pair::inc(
                    LvalueRef::bind(
                        &raw mut (*(x3)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Pair)
                            .add((i as usize))),
                    ),
                    -10_i32,
                );
                assert!((((*p3_1.offset((i) as isize)).x) == (-11_i32)));
                assert!((((*p3_1.offset((i) as isize)).y) == (-12_i32)));
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn unique_ptr_that_wraps_container_3() {
    let mut v: Option<Box<[Vec<libc::c_char>]>> =
        Some((0..(2_usize)).map(|_| vec![0]).collect::<Box<[_]>>());
    let _dtor_v = std::mem::DropGuard::new(&raw mut v, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        (((*(v)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr()
                as *mut Vec<libc::c_char>)
            .add((0_usize)))
        .len()
            - 1)
            == (0_usize))
    );
    assert!(
        (((*(v)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr()
                as *mut Vec<libc::c_char>)
            .add((1_usize)))
        .len()
            - 1)
            == (0_usize))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: Option<Box<i32>> = {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<i32>::zero_init());
            <i32 as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<i32>>::bind(temporary!(__tmp_6 = 0)),),
            );
            Some(__value)
        }
    };
    let _dtor_x = std::mem::DropGuard::new(&raw mut x, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut safe_ptr: Option<Box<SafePointer>> = {
        temporary!(__tmp_7: SafePointer = ZeroInitialization::zero_init());
        {
            let mut __value = Box::new(<SafePointer>::zero_init());
            <SafePointer as ConstructibleFrom<_, OrphanRuleMarker>>::construct_from(
                &raw mut *__value,
                (<RvalueRef<SafePointer>>::bind(temporary!(
                    __tmp_7 = SafePointer { ptr: (x).take() }
                )),),
            );
            Some(__value)
        }
    };
    let _dtor_safe_ptr = std::mem::DropGuard::new(&raw mut safe_ptr, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    DoStuffWithSafePointer_0(LvalueRef::bind(&mut safe_ptr));
    {
        temporary!(__tmp_8: Option<Box<SafePointer>> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_8 = (safe_ptr).take());
                Consume_1(ParameterObject::bind(&mut __tmp_8))
            }) == (60))
        )
    };
    let mut p: Option<Box<i32>> = Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32)));
    let _dtor_p = std::mem::DropGuard::new(&raw mut p, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut __tmp_9 = { (Box::leak(Box::new(2)) as *mut i32) };
        (p) = if (__tmp_9).is_null() {
            None
        } else {
            Some(Box::from_raw((__tmp_9)))
        }
    };
    assert!(
        ((*(p)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const i32 as *mut i32))
            == (2))
    );
    (p) = None;
    assert!(((p).is_none()));
    unique_ptr_that_wraps_container_3();
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for i32 {
    unsafe fn construct_from(p: *mut i32, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for Pair {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for SafePointer {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            SafePointer::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Constructor<()> for Pair {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

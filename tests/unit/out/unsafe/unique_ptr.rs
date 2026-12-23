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
    let mut x1: Option<Box<i32>> = Some(new_object::<i32, _, _>(0));
    let _dtor_x1 = std::mem::DropGuard::new(&raw mut x1, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut x2: Option<Box<i32>> = Some(new_object::<i32, _, _>(0));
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
        (__tmp_0,) => {
            (*__tmp_0) = (x1).take();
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
    let mut x3: Option<Box<i32>> = Some(new_object::<i32, _, _>(10));
    let _dtor_x3 = std::mem::DropGuard::new(&raw mut x3, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut x4: Option<Box<i32>> = Some(new_object::<i32, _, _>(20));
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
    let mut pair: Option<Box<Pair>> = Some(new_object::<Pair, _, _>(Pair {
        x: (*raw_ptr2),
        y: 5,
    }));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Point {
    pub x: i32,
    pub y: i64,
}
impl Point {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).x).write(a);
        (&raw mut (*this).y).write((b as i64));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct SelfPointer {
    pub self_: *mut SelfPointer,
}
impl SelfPointer {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).self_).write(this);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Incremented {
    pub n: i32,
}
impl Incremented {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).n).write(a);
        (*this).n.prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct MoveCounter {
    pub moves: i32,
}
impl MoveCounter {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).moves).write(a);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<MoveCounter>) {
        let o = (o.as_ptr() as *mut MoveCounter);
        (&raw mut (*this).moves).write((((*o).moves) + (1)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct DestroyCounter {
    pub target: *mut i32,
}
impl DestroyCounter {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).target).write(p);
    }
}
impl Destructible for DestroyCounter {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut DestroyCounter);
        (*(*this).target).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Text {
    pub constant: bool,
}
impl Text {
    pub unsafe fn constructor_1(this: *mut Self, mut s: *mut libc::c_char) {
        (&raw mut (*this).constant).write(false);
        (*this).constant = (s).is_null();
    }
    pub unsafe fn constructor_2(this: *mut Self, mut s: *const libc::c_char) {
        (&raw mut (*this).constant).write(false);
        (*this).constant = !((s).is_null());
    }
}
pub unsafe fn make_unique_constructors_4() {
    let mut k: i32 = 5;
    let mut simple: Option<Box<Point>> = Some(new_object::<Point, _, _>({
        let mut __v: Point = ZeroInitialization::zero_init();
        Point::constructor_1(&raw mut __v, 3, 4);
        __v
    }));
    let _dtor_simple = std::mem::DropGuard::new(&raw mut simple, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut lvalues: Option<Box<Point>> = Some(new_object::<Point, _, _>({
        let mut __v: Point = ZeroInitialization::zero_init();
        Point::constructor_1(&raw mut __v, k, k);
        __v
    }));
    let _dtor_lvalues = std::mem::DropGuard::new(&raw mut lvalues, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut copy: Option<Box<Point>> = Some(new_object::<Point, _, _>(
        (*(simple)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point)),
    ));
    let _dtor_copy = std::mem::DropGuard::new(&raw mut copy, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        ((((*(simple)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
        .x) == (3))
            && (((*(simple)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
            .y) == (4_i64)))
    );
    assert!(
        ((((*(lvalues)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
        .x) == (5))
            && (((*(lvalues)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
            .y) == (5_i64)))
    );
    assert!(
        ((((*(copy)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
        .x) == (3))
            && (((*(copy)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
            .y) == (4_i64)))
    );
    let mut reads_last: Option<Box<Point>> = Some(new_object::<Point, _, _>((
        <LvalueRef<i32>>::bind(&mut k),
        <RvalueRef<i32>>::bind(&mut (k.postfix_inc())),
    )));
    let _dtor_reads_last = std::mem::DropGuard::new(&raw mut reads_last, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        ((((*(reads_last)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
        .x) == (6))
            && (((*(reads_last)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
            .y) == (5_i64)))
    );
    let mut self_: Option<Box<SelfPointer>> =
        Some(new_object::<SelfPointer, _, _>((<RvalueRef<i32>>::bind(
            &mut (1),
        ),)));
    let _dtor_self_ = std::mem::DropGuard::new(&raw mut self_, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        (((*(self_)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const SelfPointer
                as *mut SelfPointer))
        .self_)
            == ((self_)
                .as_deref_mut()
                .map_or(::std::ptr::null_mut(), |v| v as *mut SelfPointer)))
    );
    let mut body: Option<Box<Incremented>> =
        Some(new_object::<Incremented, _, _>((<RvalueRef<i32>>::bind(
            &mut (1),
        ),)));
    let _dtor_body = std::mem::DropGuard::new(&raw mut body, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        (((*(body)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Incremented
                as *mut Incremented))
        .n) == (2))
    );
    let mut in_place: Option<Box<MoveCounter>> = Some(new_object::<MoveCounter, _, _>((
        <RvalueRef<i32>>::bind(&mut (0)),
    )));
    let _dtor_in_place = std::mem::DropGuard::new(&raw mut in_place, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut moved: Option<Box<MoveCounter>> = {
        temporary!(__tmp_1: MoveCounter = ZeroInitialization::zero_init());
        Some(new_object::<MoveCounter, _, _>((
            <RvalueRef<MoveCounter>>::bind(temporary!(
                __tmp_1,
                MoveCounter::constructor_1(&raw mut __tmp_1, 0)
            )),
        )))
    };
    let _dtor_moved = std::mem::DropGuard::new(&raw mut moved, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        ((((*(in_place)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const MoveCounter
                as *mut MoveCounter))
        .moves)
            == (0))
            && (((*(moved)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const MoveCounter
                    as *mut MoveCounter))
            .moves)
                == (1)))
    );
    let mut buffer: [libc::c_char; 2] = std::mem::transmute(*b"a\0");
    let mut text: *mut libc::c_char = buffer.as_mut_ptr();
    let mut constant_text: *const libc::c_char = (buffer.as_mut_ptr()).cast_const();
    {
        temporary!(__tmp_2: Option<Box<Text>> = ZeroInitialization::zero_init());
        assert!(
            (!((*(*temporary!(
                __tmp_2 = Some(new_object::<Text, _, _>((
                    <LvalueRef<*mut libc::c_char>>::bind(&mut text),
                )))
            ))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Text as *mut Text))
            .constant))
        )
    };
    {
        temporary!(__tmp_3: Option<Box<Text>> = ZeroInitialization::zero_init());
        assert!(
            ((*(*temporary!(
                __tmp_3 = Some(new_object::<Text, _, _>((
                    <LvalueRef<*const libc::c_char>>::bind(&mut constant_text),
                )))
            ))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Text as *mut Text))
            .constant)
        )
    };
    let mut size: usize = 6_usize;
    let mut from_size: Option<Box<Point>> = Some(new_object::<Point, _, _>({
        let mut __v: Point = ZeroInitialization::zero_init();
        Point::constructor_1(&raw mut __v, (size as i32), (size as i32));
        __v
    }));
    let _dtor_from_size = std::mem::DropGuard::new(&raw mut from_size, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut moves: Option<Box<MoveCounter>> =
        Some(new_object::<MoveCounter, _, _>((<LvalueRef<u64>>::bind(
            &mut *(&raw mut size).cast::<u64>(),
        ),)));
    let _dtor_moves = std::mem::DropGuard::new(&raw mut moves, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut scalar: Option<Box<u64>> = Some(new_object::<u64, _, _>((size as u64)));
    let _dtor_scalar = std::mem::DropGuard::new(&raw mut scalar, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut array: Option<Box<[i32]>> = Some((0..(size)).map(|_| 0_i32).collect::<Box<[_]>>());
    let _dtor_array = std::mem::DropGuard::new(&raw mut array, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        (((((*(from_size)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Point as *mut Point))
        .y) == (6_i64))
            && (((*(moves)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const MoveCounter
                    as *mut MoveCounter))
            .moves)
                == (6)))
            && ((*(scalar)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const u64 as *mut u64))
                == (6_u64)))
    );
    assert!(
        ((*(array)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add(((size).wrapping_sub(1_usize))))
            == (0))
    );
    let mut destroyed: i32 = 0;
    let mut counter: Option<Box<DestroyCounter>> = Some(new_object::<DestroyCounter, _, _>((
        <RvalueRef<*mut i32>>::bind(&mut (&mut destroyed as *mut i32)),
    )));
    let _dtor_counter = std::mem::DropGuard::new(&raw mut counter, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    assert!(
        (((destroyed) == (0))
            && (((*(counter)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const DestroyCounter
                    as *mut DestroyCounter))
            .target)
                == (&mut destroyed as *mut i32)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: Option<Box<i32>> = Some(new_object::<i32, _, _>(0));
    let _dtor_x = std::mem::DropGuard::new(&raw mut x, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut safe_ptr: Option<Box<SafePointer>> = {
        temporary!(__tmp_4: SafePointer = ZeroInitialization::zero_init());
        Some(new_object::<SafePointer, _, _>((
            <RvalueRef<SafePointer>>::bind(temporary!(__tmp_4 = SafePointer { ptr: (x).take() })),
        )))
    };
    let _dtor_safe_ptr = std::mem::DropGuard::new(&raw mut safe_ptr, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    DoStuffWithSafePointer_0(LvalueRef::bind(&mut safe_ptr));
    {
        temporary!(__tmp_5: Option<Box<SafePointer>> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_5 = (safe_ptr).take());
                Consume_1(ParameterObject::bind(&mut __tmp_5))
            }) == (60))
        )
    };
    let mut p: Option<Box<i32>> = Some(Box::from_raw((Box::leak(Box::new(1)) as *mut i32)));
    let _dtor_p = std::mem::DropGuard::new(&raw mut p, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut __tmp_6 = { (Box::leak(Box::new(2)) as *mut i32) };
        (p) = if (__tmp_6).is_null() {
            None
        } else {
            Some(Box::from_raw((__tmp_6)))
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
    make_unique_constructors_4();
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<i32>, RvalueRef<i32>), OrphanRuleMarker> for Point {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<i32>, RvalueRef<i32>)) {
        let (args_1, args_2) = __args;
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Point::constructor_1(__p, (*args_1), (*args_2));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for SelfPointer {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            SelfPointer::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for Incremented {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Incremented::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<i32>,), OrphanRuleMarker> for MoveCounter {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            MoveCounter::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for MoveCounter {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            MoveCounter::constructor_2(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<*mut libc::c_char>,), OrphanRuleMarker> for Text {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<*mut libc::c_char>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut *mut libc::c_char);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Text::constructor_1(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<*const libc::c_char>,), OrphanRuleMarker> for Text {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<*const libc::c_char>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut *const libc::c_char);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Text::constructor_2(__p, (*args));
            __p
        });
    }
}
impl ConstructibleFrom<(LvalueRef<u64>,), OrphanRuleMarker> for MoveCounter {
    unsafe fn construct_from(p: *mut Self, __args: (LvalueRef<u64>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut u64);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            MoveCounter::constructor_1(__p, ((*args) as i32));
            __p
        });
    }
}
impl ConstructibleFrom<(RvalueRef<*mut i32>,), OrphanRuleMarker> for DestroyCounter {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<*mut i32>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            DestroyCounter::constructor_1(__p, (*args));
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

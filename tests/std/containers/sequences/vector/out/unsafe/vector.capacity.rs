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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Foo {
    pub v: i32,
    pub w: i32,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        unsafe { Foo { v: 0_i32, w: 7 } }
    }
}
pub unsafe fn test_0() {
    object!(v, (CxxVector<Foo>), |v| Constructor::construct(
        (v),
        ((1_usize),)
    ));
    (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut Foo)).v = 5;
    (*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut Foo)).w = 9;
    CxxVector::resize((&mut v).bind_lvalue(), (0_usize));
    CxxVector::resize((&mut v).bind_lvalue(), (2_usize));
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr() as *mut Foo)).v)
            == (0))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Foo))
                .w)
                == (7)))
    );
    assert!(
        ((((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr() as *mut Foo)).v)
            == (0))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Foo))
                .w)
                == (7)))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
)]
pub struct p18_copy_insertable_only_Fixed {
    pub v: i32,
}
impl p18_copy_insertable_only_Fixed {
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<p18_copy_insertable_only_Fixed>>,
    ) {
        let this = (this.as_ptr() as *mut p18_copy_insertable_only_Fixed);
        let _a0 = (_a0.as_ptr() as *const p18_copy_insertable_only_Fixed);
        assert!((false));
    }
}
impl CopyAssignable for p18_copy_insertable_only_Fixed {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        p18_copy_insertable_only_Fixed::copy_assign(
            this,
            LvalueRef::bind((src.as_ptr() as *const p18_copy_insertable_only_Fixed)),
        );
        this
    }
}
impl MoveAssignable for p18_copy_insertable_only_Fixed {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        p18_copy_insertable_only_Fixed::copy_assign(
            this,
            LvalueRef::bind((src.as_ptr() as *mut p18_copy_insertable_only_Fixed)),
        );
        this
    }
}
pub unsafe fn test_1() {
    object!(v, (CxxVector<p18_copy_insertable_only_Fixed>), |v| {
        Constructor::construct(
            (v),
            ((&mut (CxxInitializerList::new(
                (&mut ([p18_copy_insertable_only_Fixed { v: 1 }])
                    as *const p18_copy_insertable_only_Fixed),
                1,
            )))
                .bind_parameter_object(),),
        )
    });
    CxxVector::resize_value(
        (&mut v).bind_lvalue(),
        (4_usize),
        ((CxxVector::element((&mut v).bind_lvalue(), (0_usize))).as_ptr()
            as *mut p18_copy_insertable_only_Fixed)
            .bind_lvalue_const(),
    );
    assert!(((CxxVector::size((&mut v).bind_lvalue_const())) == (4_usize)));
    {
        let mut __begin1: RandomAccessIterator<p18_copy_insertable_only_Fixed> =
            CxxVector::begin((&mut v).bind_lvalue());
        let mut __end1: RandomAccessIterator<p18_copy_insertable_only_Fixed> =
            CxxVector::end((&mut v).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let f: *const p18_copy_insertable_only_Fixed =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut p18_copy_insertable_only_Fixed));
            assert!((((*f).v) == (1)));
        }
    }
    CxxVector::resize_value(
        (&mut v).bind_lvalue(),
        (2_usize),
        (&mut (p18_copy_insertable_only_Fixed { v: 9 })).bind_lvalue_const(),
    );
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (2_usize))
            && (((*((CxxVector::element((&mut v).bind_lvalue(), (1_usize))).as_ptr()
                as *mut p18_copy_insertable_only_Fixed))
                .v)
                == (1)))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    return 0;
}
impl Constructor<()> for Foo {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Foo {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p18_copy_insertable_only_Fixed {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for p18_copy_insertable_only_Fixed {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

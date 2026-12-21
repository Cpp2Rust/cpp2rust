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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Foo {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub w: i32,
}
impl Foo {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        { Foo { v: 0_i32, w: 7 } }
    }
}
pub fn test_0() {
    object!(v, (CxxVector<Foo>), |v| Constructor::construct(
        (v.clone()),
        ((1_usize),)
    ));
    field!(
        CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)),
        v
    )
    .write(5);
    field!(
        CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)),
        w
    )
    .write(9);
    CxxVector::resize((v.as_pointer()).bind_lvalue(), (0_usize));
    CxxVector::resize((v.as_pointer()).bind_lvalue(), (2_usize));
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.v) == 0)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.w)
                == 7))
    );
    assert!(
        ((CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).with(|__s| __s.v) == 0)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).with(|__s| __s.w)
                == 7))
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    CppRecord,
    VaArg,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(4)]
pub struct p18_copy_insertable_only_Fixed {
    #[offset(0)]
    pub v: i32,
}
impl p18_copy_insertable_only_Fixed {
    pub fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<p18_copy_insertable_only_Fixed>>,
    ) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
        assert!((false));
    }
}
impl CopyAssignable for p18_copy_insertable_only_Fixed {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        p18_copy_insertable_only_Fixed::copy_assign(
            this.clone(),
            LvalueRef::bind(src.as_pointer()),
        );
        this
    }
}
impl MoveAssignable for p18_copy_insertable_only_Fixed {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        p18_copy_insertable_only_Fixed::copy_assign(
            this.clone(),
            LvalueRef::bind(src.as_pointer()),
        );
        this
    }
}
pub fn test_1() {
    object!(v, (CxxVector<p18_copy_insertable_only_Fixed>), |v| {
        Constructor::construct(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    p18_copy_insertable_only_Fixed { v: 1 },
                ]))))
                .decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        (4_usize),
        (CxxVector::element((v.as_pointer()).bind_lvalue(), (0_usize))).bind_lvalue_const(),
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize));
    {
        object!(
            __begin1,
            (RandomAccessIterator<p18_copy_insertable_only_Fixed>),
            |__begin1| (__begin1.clone()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
        );
        object!(
            __end1,
            (RandomAccessIterator<p18_copy_insertable_only_Fixed>),
            |__end1| (__end1.clone()).write(CxxVector::end((v.as_pointer()).bind_lvalue()))
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let f: Ptr<p18_copy_insertable_only_Fixed> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            assert!((f.with(|__s| __s.v) == 1));
        }
    }
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        (2_usize),
        ((Rc::new(RefCell::new(p18_copy_insertable_only_Fixed { v: 9 }))).as_pointer())
            .bind_lvalue_const(),
    );
    assert!(
        ((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), (1_usize)).with(|__s| __s.v)
                == 1))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for Foo {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p18_copy_insertable_only_Fixed {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()));
    }
}
impl Constructor<()> for Foo {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p18_copy_insertable_only_Fixed {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()));
    }
}
pub fn __cpp2rust_init_globals() {}

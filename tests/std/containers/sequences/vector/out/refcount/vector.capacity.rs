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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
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
    object!(v, CxxVector<Foo>, |v| Constructor::constructor(
        (v.clone()),
        (1_usize,)
    ));
    field!(
        CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize),
        v
    )
    .write(5);
    field!(
        CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize),
        w
    )
    .write(9);
    CxxVector::resize((v.as_pointer()).bind_lvalue(), 0_usize);
    CxxVector::resize((v.as_pointer()).bind_lvalue(), 2_usize);
    assert!(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.v) == 0)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.w) == 7)
    );
    assert!(
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v) == 0)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.w) == 7)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p18_copy_insertable_only_Fixed {
    #[offset(0)]
    pub v: i32,
}
pub fn test_1() {
    object!(v, CxxVector<p18_copy_insertable_only_Fixed>, |v| {
        temporary!(__tmp_1: Value<Box<[ p18_copy_insertable_only_Fixed ]> > );
        temporary!(__tmp_0: Value<CxxInitializerList<p18_copy_insertable_only_Fixed> >);
        Constructor::constructor(
            (v.clone()),
            (({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(
                                __tmp_1 = Rc::new(RefCell::new(Box::new([
                                    p18_copy_insertable_only_Fixed { v: 1 },
                                ])))
                            );
                            __tmp_1.decay()
                        },
                        1
                    )))
                );
                __tmp_0.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        4_usize,
        (CxxVector::element((v.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue_const(),
    );
    assert!((CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 4_usize));
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let f: Ptr<p18_copy_insertable_only_Fixed> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            assert!((f.with(|__s| __s.v) == 1));
        }
    }
    {
        temporary!(__tmp_2: Value<p18_copy_insertable_only_Fixed >);
        CxxVector::resize_value(
            (v.as_pointer()).bind_lvalue(),
            2_usize,
            ({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(p18_copy_insertable_only_Fixed { v: 9 }))
                );
                __tmp_2.as_pointer()
            })
            .bind_lvalue_const(),
        )
    };
    assert!(
        (CxxVector::size((v.as_pointer()).bind_lvalue_const()) == 2_usize)
            && (CxxVector::element((v.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.v) == 1)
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
pub fn __cpp2rust_init_globals() {}

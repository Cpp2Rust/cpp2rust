extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = Ptr::<i8>::from_string_literal(b"hello").to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_x =
        std::mem::DropGuard::new(x.clone(), |__p| Destructible::destroy(__p.as_pointer()));
    {
        'loop_: for __begin1 in Iterator::new(
            RandomAccessIterator::Vec(x.decay()),
            RandomAccessIterator::Vec(x.decay().to_last()),
        ) {
            let c: Ptr<i8> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            c.with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            RandomAccessIterator::Vec(x.decay()),
            RandomAccessIterator::Vec(x.decay().to_last()),
        ) {
            let c: Ptr<i8> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            printf!(b"%c\n", ((c.read()) as i32));
        }
    }
    {
        'loop_: for __begin1 in Iterator::new(
            RandomAccessIterator::Vec(x.decay()),
            RandomAccessIterator::Vec(x.decay().to_last()),
        ) {
            let mut c: i8 = (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                .as_pointer()
                .read());
            printf!(b"%c\n", (c as i32));
        }
    }
    object!(v, CxxVector<Ptr<i32>>, |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    {
        temporary!(__tmp_0: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_0 = Rc::new(RefCell::new(Ptr::alloc(2))))).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_1 = Rc::new(RefCell::new(Ptr::alloc(3))))).bind_rvalue(),
        )
    };
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin((v.as_pointer()).bind_lvalue()),
            CxxVector::end((v.as_pointer()).bind_lvalue()),
        ) {
            let mut p: Ptr<i32> =
                (Indirection::indirection(((__begin1).clone()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            printf!(b"%d\n", (p.read()));
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}

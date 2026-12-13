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
        object!(__begin1, (RandomAccessIterator<i8>), |__begin1| (__begin1
            .clone())
        .write(RandomAccessIterator::Vec(x.decay())));
        object!(__end1, (RandomAccessIterator<i8>), |__end1| (__end1
            .clone())
        .write(RandomAccessIterator::Vec(x.decay().to_last())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Ptr<i8> = ({
                let __r: Value<<RandomAccessIterator<i8> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer();
            c.with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i8>), |__begin1| (__begin1
            .clone())
        .write(RandomAccessIterator::Vec(x.decay())));
        object!(__end1, (RandomAccessIterator<i8>), |__end1| (__end1
            .clone())
        .write(RandomAccessIterator::Vec(x.decay().to_last())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let c: Ptr<i8> = ({
                let __r: Value<<RandomAccessIterator<i8> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer();
            printf!(b"%c\n", ((c.read()) as i32));
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<i8>), |__begin1| (__begin1
            .clone())
        .write(RandomAccessIterator::Vec(x.decay())));
        object!(__end1, (RandomAccessIterator<i8>), |__end1| (__end1
            .clone())
        .write(RandomAccessIterator::Vec(x.decay().to_last())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 = (({
                let __r: Value<<RandomAccessIterator<i8> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer()
            .read());
            printf!(b"%c\n", (c as i32));
        }
    }
    object!(v, (CxxVector<Ptr<i32>>), |v| {
        DefaultConstructible::default_constructor((v.clone()))
    });
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(Ptr::alloc(2)))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(Ptr::alloc(3)))).as_pointer()).bind_rvalue(),
    );
    {
        object!(__begin1, (RandomAccessIterator<Ptr<i32>>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin((v.as_pointer()).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<Ptr<i32>>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((v.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut p: Ptr<i32> = (({
                let __r: Value<<RandomAccessIterator<Ptr<i32>> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Indirection::indirection(
                    __r.as_pointer(),
                    (__begin1.as_pointer()).bind_lvalue_const(),
                );
                Rc::try_unwrap(__r).ok().unwrap().into_inner()
            })
            .as_pointer()
            .read());
            printf!(b"%d\n", (p.read()));
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}

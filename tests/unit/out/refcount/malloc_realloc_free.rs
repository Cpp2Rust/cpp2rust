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
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut p: Ptr<i32> =
            libcc2rs::malloc_refcount(::std::mem::size_of::<i32>()).reinterpret_cast::<i32>();
        p.write(42);
        assert!(((p.read()) == 42));
        libcc2rs::free_refcount((p).to_any());
        let mut arr: Ptr<i32> = libcc2rs::malloc_refcount(
            (4_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)),
        )
        .reinterpret_cast::<i32>();
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 4) {
                'for_body: {
                    {
                        let __place = elem!(arr, (*i.borrow()));
                        __place.write({ ((*i.borrow()) * 10) })
                    };
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        assert!(((elem!(arr, 0).read()) == 0));
        assert!(((elem!(arr, 3).read()) == 30));
        libcc2rs::free_refcount((arr).to_any());
        let mut grow: Ptr<i32> = libcc2rs::malloc_refcount(
            (2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)),
        )
        .reinterpret_cast::<i32>();
        elem!(grow, 0).write(1);
        elem!(grow, 1).write(2);
        grow = libcc2rs::realloc_refcount(
            (grow).to_any(),
            (4_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)),
        )
        .reinterpret_cast::<i32>();
        elem!(grow, 2).write(3);
        elem!(grow, 3).write(4);
        assert!(((elem!(grow, 0).read()) == 1));
        assert!(((elem!(grow, 1).read()) == 2));
        assert!(((elem!(grow, 2).read()) == 3));
        assert!(((elem!(grow, 3).read()) == 4));
        libcc2rs::free_refcount((grow).to_any());
        let mut zeros: Ptr<i32> = libcc2rs::calloc_refcount(4_usize, ::std::mem::size_of::<i32>())
            .reinterpret_cast::<i32>();
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 4) {
                'for_body: {
                    assert!(({ ((elem!(zeros, (*i.borrow())).read()) == 0) }));
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        libcc2rs::free_refcount((zeros).to_any());
    }
    let mut pmalloc: FnPtr<fn(usize) -> AnyPtr> =
        FnPtr::<fn(usize) -> AnyPtr>::new(libcc2rs::malloc_refcount);
    let mut pfree: FnPtr<fn(AnyPtr)> = FnPtr::<fn(AnyPtr)>::new(libcc2rs::free_refcount);
    let mut prealloc: FnPtr<fn(AnyPtr, usize) -> AnyPtr> =
        FnPtr::<fn(AnyPtr, usize) -> AnyPtr>::new(libcc2rs::realloc_refcount);
    let mut pcalloc: FnPtr<fn(usize, usize) -> AnyPtr> =
        FnPtr::<fn(usize, usize) -> AnyPtr>::new(libcc2rs::calloc_refcount);
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut p: Ptr<i32> =
            ({ pmalloc.call(::std::mem::size_of::<i32>()) }).reinterpret_cast::<i32>();
        p.write(42);
        assert!(((p.read()) == 42));
        ({ pfree.call((p).to_any()) });
        let mut arr: Ptr<i32> =
            ({ pmalloc.call((4_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))) })
                .reinterpret_cast::<i32>();
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 4) {
                'for_body: {
                    {
                        let __place = elem!(arr, (*i.borrow()));
                        __place.write({ ((*i.borrow()) * 10) })
                    };
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        assert!(((elem!(arr, 0).read()) == 0));
        assert!(((elem!(arr, 3).read()) == 30));
        ({ pfree.call((arr).to_any()) });
        let mut grow: Ptr<i32> =
            ({ pmalloc.call((2_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))) })
                .reinterpret_cast::<i32>();
        elem!(grow, 0).write(1);
        elem!(grow, 1).write(2);
        grow = ({
            prealloc.call(
                (grow).to_any(),
                (4_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)),
            )
        })
        .reinterpret_cast::<i32>();
        elem!(grow, 2).write(3);
        elem!(grow, 3).write(4);
        assert!(((elem!(grow, 0).read()) == 1));
        assert!(((elem!(grow, 1).read()) == 2));
        assert!(((elem!(grow, 2).read()) == 3));
        assert!(((elem!(grow, 3).read()) == 4));
        ({ pfree.call((grow).to_any()) });
        let mut zeros: Ptr<i32> =
            ({ pcalloc.call(4_usize, ::std::mem::size_of::<i32>()) }).reinterpret_cast::<i32>();
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < 4) {
                'for_body: {
                    assert!(({ ((elem!(zeros, (*i.borrow())).read()) == 0) }));
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        ({ pfree.call((zeros).to_any()) });
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}

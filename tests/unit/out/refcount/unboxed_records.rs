extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(8)]
pub struct Inner {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(48)]
pub struct Cookie {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub data: Ptr<i32>,
    #[offset(16)]
    #[byte_size(8)]
    pub in_: Ptr<i32>,
    #[offset(24)]
    #[byte_size(8)]
    pub inner: Inner,
    #[offset(32)]
    #[byte_size(16)]
    #[array_len(4)]
    pub arr: Box<[i32]>,
}
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(4)]
pub struct Counter {
    #[offset(0)]
    pub n: i32,
}
impl Counter {
    pub fn inc(this: Ptr<Self>) {
        PrefixIncrement::prefix_increment((field_ptr!(this, n)).bind_lvalue());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Counter {
    fn default() -> Self {
        { Counter { n: 0 } }
    }
}
pub fn set_0(mut p: Ptr<i32>, mut v: i32) {
    p.write(v);
}
pub fn get_1(c: Ptr<Cookie>) -> i32 {
    return c.with(|__s| __s.x);
}
pub fn first_2(mut p: Ptr<i32>) -> i32 {
    return (elem!(p, 0).read());
}
pub fn consume_3(cookie: Ptr<Cookie>) -> i32 {
    let mut c: Cookie = (*cookie.upgrade().deref()).clone();
    let mut sum: i32 = 0;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 4) {
            'for_body: {
                {
                    let __place = elem!(c.data, (*i.borrow()));
                    __place.write({ ({ (elem!(c.in_, (*i.borrow())).read()) } * { c.x }) })
                };
                sum += (elem!(c.data, (*i.borrow())).read());
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    c.x = sum;
    c.inner.a += c.x;
    c.arr[(1) as usize] = c.inner.a;
    let __rhs = ({ c.arr[(1) as usize] } + { ({ first_2((c.in_).clone()) }) });
    c.data.write(__rhs);
    ({ set_0(c.data.offset((1) as isize), ({ first_2((c.data).clone()) })) });
    return (c.x + c.inner.b);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let data: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([0, 0, 0, 0])));
    let in_: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([1, 2, 3, 4])));
    let cookie: Value<Cookie> = Rc::new(RefCell::new(<Cookie>::default()));
    (*cookie.borrow_mut()).x = 2;
    (*cookie.borrow_mut()).data = data.decay();
    (*cookie.borrow_mut()).in_ = in_.decay();
    (*cookie.borrow_mut()).inner.a = 1;
    (*cookie.borrow_mut()).inner.b = 3;
    assert!((({ consume_3(cookie.as_pointer(),) }) == 23));
    assert!(
        ({
            (((*data.borrow())[(0) as usize] == 22) && ((*data.borrow())[(1) as usize] == 22))
                && ((*data.borrow())[(3) as usize] == 8)
        })
    );
    assert!((({ get_1(cookie.as_pointer(),) }) == 2));
    let local: Value<Inner> = Rc::new(RefCell::new(<Inner>::default()));
    (*local.borrow_mut()).a = 4;
    (*local.borrow_mut()).b = ({ (*local.borrow()).a } * 2);
    PrefixIncrement::prefix_increment((field_ptr!(local.as_pointer(), a)).bind_lvalue());
    assert!((({ (*local.borrow()).a } + { (*local.borrow()).b }) == 13));
    let field_addr: Value<Inner> = Rc::new(RefCell::new(Inner { a: 0, b: 0 }));
    ({ set_0((field_ptr!(field_addr.as_pointer(), b)), 7) });
    assert!(({ (*field_addr.borrow()).b } == 7));
    let counter: Value<Counter> = Rc::new(RefCell::new(<Counter>::default()));
    ({ Counter::inc(counter.as_pointer()) });
    assert!(({ (*counter.borrow()).n } == 1));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn foo_0(mut x: i32) -> i32 {
    return x;
}
pub fn foo_1(mut x: Ptr<i32>) -> i32 {
    return (x.read());
}
pub fn foo_2(mut x: Ptr<i32>, mut y: Ptr<i32>) -> i32 {
    return ({ (x.read()) } + { (y.read()) });
}
pub fn foo_3(mut x: Ptr<i32>, mut y: Ptr<i32>, z: LvalueRef<i32>) -> i32 {
    let z = z.as_pointer();
    return ({ ({ (x.read()) } + { (y.read()) }) } + { (z.read()) });
}
pub fn bar_4(x: LvalueRef<i32>) -> i32 {
    let x = x.as_pointer();
    return (x.read());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Foo {}
impl Foo {
    pub fn foo_1(this: LvalueRef<Const<Self>>) {
        let this = this.as_pointer();
    }
    pub fn foo_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn method_3(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
    }
    pub fn method_4(this: LvalueRef<Const<Self>>, mut x: i32) {
        let this = this.as_pointer();
    }
    pub fn method2_5(this: LvalueRef<Const<Self>>, mut x: i32, mut y: i32) {
        let this = this.as_pointer();
    }
    pub fn method2_6(this: LvalueRef<Const<Self>>, mut x: f64, mut y: f64) {
        let this = this.as_pointer();
    }
}
pub fn func_5(mut x: i32) -> i32 {
    return 1;
}
pub fn func_6(mut x: Ptr<i32>) -> i32 {
    return 1;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let mut out: i32 = 0;
    out += ({ foo_0(0) });
    out += ({ foo_1((x.as_pointer())) });
    out += ({ bar_4(LvalueRef::bind(x.as_pointer())) });
    out += ({
        foo_3(
            (x.as_pointer()),
            (x.as_pointer()),
            LvalueRef::bind(x.as_pointer()),
        )
    });
    out += ({ foo_2((x.as_pointer()), (x.as_pointer())) });
    let mut bar: i32 = 5;
    out += ((bar + ({ foo_0(0) })) + ({ foo_1((x.as_pointer())) }));
    let foo1: Value<Foo> = Rc::new(RefCell::new(<Foo>::default()));
    let foo2: Value<Foo> = Rc::new(RefCell::new(<Foo>::default()));
    ({ Foo::foo_2(LvalueRef::bind(foo1.as_pointer())) });
    ({ Foo::method_3(LvalueRef::bind(foo1.as_pointer()), 1) });
    ({ Foo::foo_1(LvalueRef::bind(foo2.as_pointer())) });
    ({ Foo::method_4(LvalueRef::bind(foo2.as_pointer()), 2) });
    assert!((out == 13));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

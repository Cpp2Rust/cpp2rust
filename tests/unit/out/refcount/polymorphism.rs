extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub trait Animal {
    fn bark(&self) -> bool;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    CppRecord,
    VaArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(8)]
pub struct Dog {}
impl Dog {
    pub fn constructor_1(this: Ptr<Self>) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    CppRecord,
    VaArg,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
#[byte_size(8)]
pub struct Cat {}
impl Cat {
    fn meow(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn constructor_1(this: Ptr<Self>) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Parser {
    #[offset(0)]
    pub value: i32,
}
impl Parser {
    pub fn fail(this: LvalueRef<Const<Self>>) -> ! {
        let this = this.const_cast();
        libcc2rs::cpp2rust_exit((this.with(|__s| __s.value)));
    }
    pub fn parse(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        if (x > 0) {
            return x;
        }
        ({ Parser::fail(LvalueRef::bind(this.clone())) });
    }
    pub fn parse_static(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        if (x > 0) {
            return x;
        }
        ({ Parser::fail_with(x) });
    }
}
impl Parser {
    pub fn fail_with(mut code: i32) -> ! {
        libcc2rs::cpp2rust_exit((code));
    }
}
pub trait Reporter {
    fn report(&mut self, code: i32);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(8)]
pub struct Exiter {}
impl Exiter {
    pub fn constructor_1(this: Ptr<Self>) {}
}
pub fn parse_virtual_0(mut reporter: PtrDyn<dyn Reporter>, mut x: i32) -> i32 {
    if (x > 0) {
        return x;
    }
    ({ (*reporter.upgrade().deref_mut()).report(x) });
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Fail {
    #[offset(0)]
    pub offset: i32,
}
impl Fail {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut code: i32) {
        let this = this.const_cast();
        libcc2rs::cpp2rust_exit((code + this.with(|__s| __s.offset)));
    }
}
pub fn parse_operator_1(mut x: i32) -> i32 {
    if (x > 0) {
        return x;
    }
    let fail: Value<Fail> = Rc::new(RefCell::new(Fail { offset: 0 }));
    Fail::operator_call(LvalueRef::bind(fail.as_pointer()), x);
    panic!("ub: non-void function does not return a value")
}
pub fn fail_template_2(mut code: i32) -> ! {
    libcc2rs::cpp2rust_exit((code as i32));
}
pub fn fail_template_3(mut code: i64) -> ! {
    libcc2rs::cpp2rust_exit((code as i32));
}
pub fn parse_template_4(mut x: i32) -> i32 {
    if (x > 0) {
        return x;
    }
    ({ fail_template_2(x) });
}
pub fn parse_lambda_5(mut x: i32) -> i32 {
    let fail: Value<FnPtr<fn(i32)>> =
        Rc::new(RefCell::new(FnPtr::<fn(i32)>::new(|mut code: i32| {
            libcc2rs::cpp2rust_exit((code));
        })));
    if (x > 0) {
        return x;
    }
    ({ (*fail.borrow()).call(x) });
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(dog, Dog::constructor_1());
    let mut animal: PtrDyn<dyn Animal> = (dog.as_pointer()).to_dyn::<dyn Animal>(|w| w);
    let mut eat1: bool = ({ (*animal.upgrade().deref()).bark() });
    object!(cat, Cat::constructor_1());
    animal = (cat.as_pointer()).to_dyn::<dyn Animal>(|w| w);
    let mut eat2: bool = ({ (*animal.upgrade().deref()).bark() });
    assert!(((eat1) && (!(eat2))));
    let parser: Value<Parser> = Rc::new(RefCell::new(Parser { value: 0 }));
    assert!((({ Parser::parse(LvalueRef::bind(parser.as_pointer()), 1,) }) == 1));
    assert!((({ Parser::parse_static(LvalueRef::bind(parser.as_pointer()), 2,) }) == 2));
    object!(exiter, Exiter::constructor_1());
    let mut reporter: PtrDyn<dyn Reporter> = (exiter.as_pointer()).to_dyn::<dyn Reporter>(|w| w);
    assert!((({ parse_virtual_0((reporter).clone(), 3,) }) == 3));
    assert!((({ parse_operator_1(4,) }) == 4));
    assert!((({ parse_template_4(5,) }) == 5));
    assert!((({ parse_lambda_5(6,) }) == 6));
    let mut fail: FnPtr<fn(i32)> = FnPtr::<fn(i32) -> !>::new(Parser::fail_with).cast::<fn(i32)>();
    assert!(
        ({ (fail).clone() } == { FnPtr::<fn(i32) -> !>::new(Parser::fail_with).cast::<fn(i32)>() })
    );
    let mut other: FnPtr<fn(i64)> = FnPtr::<fn(i64) -> !>::new(fail_template_3).cast::<fn(i64)>();
    assert!((!((other).is_null())));
    ({ Parser::parse(LvalueRef::bind(parser.as_pointer()), 0) });
    return 1;
}
impl Animal for Cat {
    fn bark(&self) -> bool {
        return false;
    }
}
impl Animal for Dog {
    fn bark(&self) -> bool {
        return true;
    }
}
impl Reporter for Exiter {
    fn report(&mut self, mut code: i32) {
        libcc2rs::cpp2rust_exit((code));
    }
}
pub fn __cpp2rust_init_globals() {}

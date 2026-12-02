extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(16)]
pub struct GraphNode {
    #[offset(0)]
    pub dst: u32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<GraphNode>,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(16)]
pub struct Graph {
    #[offset(0)]
    pub V: u32,
    #[offset(8)]
    #[byte_size(8)]
    pub adj: Ptr<Ptr<GraphNode>>,
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Partial {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl DefaultConstructible for Partial {
    fn default_constructor(this: &Ptr<Self>) {
        {
            PartialImpl::construct_1(this);
        }
    }
}
impl Default for Partial {
    fn default() -> Self {
        {
            Partial {
                p: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(1)]
pub struct Declared {}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultConstructible,
    TriviallyCopyable,
    Default,
)]
#[byte_size(16)]
pub struct S {
    #[offset(0)]
    pub i: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub d: Ptr<Declared>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut g: Graph = Graph {
        V: 5_u32,
        adj: Ptr::<Ptr<GraphNode>>::null(),
    };
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::new([3, 1, 4])));
    let it: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
    PartialImpl::construct_2(&it.as_pointer(), { arr.decay() });
    if ({ { (*it.borrow()).p.clone() } } != { arr.decay() }) {
        return 1;
    }
    let def: Value<Partial> = Rc::new(RefCell::new(<Partial>::zero_init()));
    PartialImpl::construct_1(&def.as_pointer());
    if !(({ (*def.borrow()).p.clone() }).is_null()) {
        return 1;
    }
    let mut s: S = S {
        i: 7,
        d: Ptr::<Declared>::null(),
    };
    if (s.i != 7) || (!((s.d).is_null())) {
        return 1;
    }
    return 0;
}
pub trait DeclaredImpl {
    fn construct(&self, mut _a0: i32) {
        unimplemented!()
    }
}
impl DeclaredImpl for Ptr<Declared> {}
pub trait GraphImpl {
    fn push(&self, src: u32, dst: u32);
}
impl GraphImpl for Ptr<Graph> {
    fn push(&self, mut src: u32, mut dst: u32) {
        elem!((*self).with(|__s| __s.adj.clone()), src).write(Ptr::alloc(GraphNode {
            dst: dst,
            next: (elem!((*self).with(|__s| __s.adj.clone()), src).read()),
        }));
        elem!((*self).with(|__s| __s.adj.clone()), dst).write(Ptr::alloc(GraphNode {
            dst: src,
            next: (elem!((*self).with(|__s| __s.adj.clone()), dst).read()),
        }));
    }
}
pub trait PartialImpl {
    fn construct_1(&self);
    fn construct_2(&self, q: Ptr<i32>);
    fn get(&self) -> Ptr<i32> {
        unimplemented!()
    }
    fn next_4(&self) -> Ptr<Partial> {
        unimplemented!()
    }
    fn next_5(&self, mut _a0: i32) -> Partial {
        unimplemented!()
    }
}
impl PartialImpl for Ptr<Partial> {
    fn construct_1(&self) {
        field!((*self), p).write(Ptr::<i32>::null());
    }
    fn construct_2(&self, mut q: Ptr<i32>) {
        field!((*self), p).write((q).clone());
    }
}
pub fn __cpp2rust_init_globals() {}

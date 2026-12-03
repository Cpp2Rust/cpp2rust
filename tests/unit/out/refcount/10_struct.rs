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
    TriviallyDefaultConstructible,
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
    TriviallyDefaultConstructible,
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
impl Graph {
    pub fn push(this: Ptr<Self>, mut src: u32, mut dst: u32) {
        elem!(this.with(|__s| __s.adj.clone()), src).write(Ptr::alloc(GraphNode {
            dst: dst,
            next: (elem!(this.with(|__s| __s.adj.clone()), src).read()),
        }));
        elem!(this.with(|__s| __s.adj.clone()), dst).write(Ptr::alloc(GraphNode {
            dst: src,
            next: (elem!(this.with(|__s| __s.adj.clone()), dst).read()),
        }));
    }
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Partial {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl ConstructibleFrom<()> for Partial {
    fn constructor(this: Ptr<Self>, _: ()) {
        field!(this, p).write(Ptr::<i32>::null());
    }
}
impl ConstructibleFrom<(Ptr<i32>,)> for Partial {
    fn constructor(this: Ptr<Self>, (mut q,): (Ptr<i32>,)) {
        field!(this, p).write((q).clone());
    }
}
impl ConstructibleFrom<(LvalueRef<Const<Ptr<i32>>>,)> for Partial {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<Ptr<i32>>>,)) {
        {
            <Partial as ConstructibleFrom<(Ptr<i32>,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConstructibleFrom<(RvalueRef<Ptr<i32>>,)> for Partial {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<Ptr<i32>>,)) {
        {
            <Partial as ConstructibleFrom<(Ptr<i32>,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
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
    TriviallyDefaultConstructible,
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
    object!(it, Partial, (Ptr<i32>,), (arr.decay(),));
    if ({ { (*it.borrow()).p.clone() } } != { arr.decay() }) {
        return 1;
    }
    object!(def, Partial);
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
pub fn __cpp2rust_init_globals() {}

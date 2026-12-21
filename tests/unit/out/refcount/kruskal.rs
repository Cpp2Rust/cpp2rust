#![feature(arbitrary_self_types)]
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Edge {
    #[offset(0)]
    pub u: i32,
    #[offset(4)]
    pub v: i32,
    #[offset(8)]
    pub weight: f64,
}
pub fn partition_0(
    arr: LvalueRef<Option<Value<Box<[Edge]>>>>,
    mut start: i32,
    mut end: i32,
) -> i32 {
    let arr = arr.as_pointer();
    let pivot: Ptr<Edge> = ({ (*arr.upgrade().deref()).decay().offset((start as usize)) });
    let mut count: i32 = 0;
    {
        let mut i: i32 = (start + 1);
        'loop_: while (i <= end) {
            'for_body: {
                if ({
                    ({ (*arr.upgrade().deref()).decay().offset((i as usize)) })
                        .with(|__s| __s.weight)
                } <= { pivot.with(|__s| __s.weight) })
                {
                    count.postfix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    let mut pidx: i32 = (start + count);
    let mut tmp: Edge = Edge {
        u: ({ (*arr.upgrade().deref()).decay().offset((pidx as usize)) }).with(|__s| __s.u),
        v: ({ (*arr.upgrade().deref()).decay().offset((pidx as usize)) }).with(|__s| __s.v),
        weight: ({ (*arr.upgrade().deref()).decay().offset((pidx as usize)) })
            .with(|__s| __s.weight),
    };
    ({ (*arr.upgrade().deref()).decay().offset((pidx as usize)) }).write(Edge {
        u: ({ (*arr.upgrade().deref()).decay().offset((start as usize)) }).with(|__s| __s.u),
        v: ({ (*arr.upgrade().deref()).decay().offset((start as usize)) }).with(|__s| __s.v),
        weight: ({ (*arr.upgrade().deref()).decay().offset((start as usize)) })
            .with(|__s| __s.weight),
    });
    ({ (*arr.upgrade().deref()).decay().offset((start as usize)) }).write(Edge {
        u: tmp.u,
        v: tmp.v,
        weight: tmp.weight,
    });
    let mut i: i32 = start;
    let mut j: i32 = end;
    'loop_: while (i < pidx) && (j > pidx) {
        'loop_: while ({
            ({ (*arr.upgrade().deref()).decay().offset((i as usize)) }).with(|__s| __s.weight)
        } <= { pivot.with(|__s| __s.weight) })
        {
            i.prefix_inc();
        }
        'loop_: while ({
            ({ (*arr.upgrade().deref()).decay().offset((j as usize)) }).with(|__s| __s.weight)
        } > { pivot.with(|__s| __s.weight) })
        {
            j.prefix_dec();
        }
        if (i < pidx) && (j > pidx) {
            tmp = Edge {
                u: ({ (*arr.upgrade().deref()).decay().offset((i as usize)) }).with(|__s| __s.u),
                v: ({ (*arr.upgrade().deref()).decay().offset((i as usize)) }).with(|__s| __s.v),
                weight: ({ (*arr.upgrade().deref()).decay().offset((i as usize)) })
                    .with(|__s| __s.weight),
            };
            ({ (*arr.upgrade().deref()).decay().offset((i as usize)) }).write(Edge {
                u: ({ (*arr.upgrade().deref()).decay().offset((j as usize)) }).with(|__s| __s.u),
                v: ({ (*arr.upgrade().deref()).decay().offset((j as usize)) }).with(|__s| __s.v),
                weight: ({ (*arr.upgrade().deref()).decay().offset((j as usize)) })
                    .with(|__s| __s.weight),
            });
            ({ (*arr.upgrade().deref()).decay().offset((j as usize)) }).write(Edge {
                u: tmp.u,
                v: tmp.v,
                weight: tmp.weight,
            });
            i.postfix_inc();
            j.postfix_dec();
        }
    }
    return pidx;
}
pub fn quicksort_1(arr: LvalueRef<Option<Value<Box<[Edge]>>>>, mut start: i32, mut end: i32) {
    let arr = arr.as_pointer();
    if (start >= end) {
        return;
    }
    let mut p: i32 = ({ partition_0(LvalueRef::bind((arr).clone()), start, end) });
    ({ quicksort_1(LvalueRef::bind((arr).clone()), start, (p - 1)) });
    ({ quicksort_1(LvalueRef::bind((arr).clone()), (p + 1), end) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct DisjointSet {
    #[offset(0)]
    #[byte_size(8)]
    pub rank: Option<Value<Box<[i32]>>>,
    #[offset(8)]
    #[byte_size(8)]
    pub parent: Option<Value<Box<[i32]>>>,
    #[offset(16)]
    pub n: i32,
}
impl DisjointSet {
    pub fn makeSet(self: LvalueRef<Self>) {
        let this = self.as_pointer();
        {
            let mut i: i32 = 0;
            'loop_: while (i < this.with(|__s| __s.n)) {
                'for_body: {
                    (this.with(|__s| __s.parent.clone()))
                        .decay()
                        .offset((i as usize))
                        .write(i);
                    (this.with(|__s| __s.rank.clone()))
                        .decay()
                        .offset((i as usize))
                        .write(1);
                }
                i.postfix_inc();
            }
        }
    }
    pub fn find(self: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        if (((this.with(|__s| __s.parent.clone()))
            .decay()
            .offset((x as usize))
            .read())
            != x)
        {
            let __rhs = ({
                this.clone().bind_lvalue().find(
                    ((this.with(|__s| __s.parent.clone()))
                        .decay()
                        .offset((x as usize))
                        .read()),
                )
            });
            (this.with(|__s| __s.parent.clone()))
                .decay()
                .offset((x as usize))
                .write(__rhs);
        }
        return ((this.with(|__s| __s.parent.clone()))
            .decay()
            .offset((x as usize))
            .read());
    }
    pub fn merge(self: LvalueRef<Self>, mut x: i32, mut y: i32) {
        let this = self.as_pointer();
        let mut xset: i32 = ({ this.clone().bind_lvalue().find(x) });
        let mut yset: i32 = ({ this.clone().bind_lvalue().find(y) });
        if (xset == yset) {
            return;
        }
        if (((this.with(|__s| __s.rank.clone()))
            .decay()
            .offset((xset as usize))
            .read())
            < ((this.with(|__s| __s.rank.clone()))
                .decay()
                .offset((yset as usize))
                .read()))
        {
            (this.with(|__s| __s.parent.clone()))
                .decay()
                .offset((xset as usize))
                .write(yset);
        } else if (((this.with(|__s| __s.rank.clone()))
            .decay()
            .offset((xset as usize))
            .read())
            > ((this.with(|__s| __s.rank.clone()))
                .decay()
                .offset((yset as usize))
                .read()))
        {
            (this.with(|__s| __s.parent.clone()))
                .decay()
                .offset((yset as usize))
                .write(xset);
        } else {
            (this.with(|__s| __s.parent.clone()))
                .decay()
                .offset((yset as usize))
                .write(xset);
            (this.with(|__s| __s.rank.clone()))
                .decay()
                .offset((xset as usize))
                .write(
                    (((this.with(|__s| __s.rank.clone()))
                        .decay()
                        .offset((xset as usize))
                        .read())
                        + 1),
                );
        }
    }
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<DisjointSet>) {
        let _a0 = _a0.as_pointer();
        field!(self, rank)
            .write(field!(_a0, rank).with_mut(|__v: &mut Option<Value<Box<[i32]>>>| __v.take()));
        field!(self, parent)
            .write(field!(_a0, parent).with_mut(|__v: &mut Option<Value<Box<[i32]>>>| __v.take()));
        field!(self, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, rank).write(None);
        field!(self, parent).write(None);
        field!(self, n).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct Graph {
    #[offset(0)]
    #[byte_size(8)]
    pub edges: Option<Value<Box<[Edge]>>>,
    #[offset(8)]
    pub V: i32,
    #[offset(12)]
    pub E: i32,
}
impl Graph {
    pub fn constructor_3(self: Ptr<Self>, _a0: RvalueRef<Graph>) {
        let _a0 = _a0.as_pointer();
        field!(self, edges)
            .write(field!(_a0, edges).with_mut(|__v: &mut Option<Value<Box<[Edge]>>>| __v.take()));
        field!(self, V).write({ (*_a0.upgrade().deref()).V });
        field!(self, E).write({ (*_a0.upgrade().deref()).E });
    }
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, edges).write(None);
        field!(self, V).write(0_i32);
        field!(self, E).write(0_i32);
    }
}
pub fn MSTKruskal_2(graph: LvalueRef<Graph>) -> f64 {
    let graph = graph.as_pointer();
    ({
        quicksort_1(
            LvalueRef::bind(field_ptr!(graph, edges)),
            0,
            (graph.with(|__s| __s.E) - 1),
        )
    });
    let set: Value<DisjointSet> = Rc::new(RefCell::new(DisjointSet {
        rank: Some(Rc::new(RefCell::new(
            (0..(graph.with(|__s| __s.V) as usize))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        ))),
        parent: Some(Rc::new(RefCell::new(
            (0..(graph.with(|__s| __s.V) as usize))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        ))),
        n: graph.with(|__s| __s.V),
    }));
    let _dtor_set = std::mem::DropGuard::new(set.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ set.as_pointer().bind_lvalue().makeSet() });
    let mut total_weight: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while ({ i } < { graph.with(|__s| __s.E) }) {
            'for_body: {
                let mut x: i32 = (graph.with(|__s| __s.edges.clone()))
                    .decay()
                    .offset((i as usize))
                    .with(|__s| __s.u);
                let mut y: i32 = (graph.with(|__s| __s.edges.clone()))
                    .decay()
                    .offset((i as usize))
                    .with(|__s| __s.v);
                let mut w: f64 = (graph.with(|__s| __s.edges.clone()))
                    .decay()
                    .offset((i as usize))
                    .with(|__s| __s.weight);
                if (({ set.as_pointer().bind_lvalue().find(x) })
                    != ({ set.as_pointer().bind_lvalue().find(y) }))
                {
                    ({ set.as_pointer().bind_lvalue().merge(x, y) });
                    total_weight += w;
                }
            }
            i.prefix_inc();
        }
    }
    return total_weight;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut V: i32 = 4;
    let mut E: i32 = 5;
    let graph: Value<Graph> = Rc::new(RefCell::new(Graph {
        edges: Some(Rc::new(RefCell::new(
            (0..(E as usize))
                .map(|_| <Edge>::default())
                .collect::<Box<[_]>>(),
        ))),
        V: V,
        E: E,
    }));
    let _dtor_graph = std::mem::DropGuard::new(graph.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((0_usize))
        .write(Edge {
            u: 0,
            v: 1,
            weight: 10_f64,
        });
    ({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((1_usize))
        .write(Edge {
            u: 1,
            v: 3,
            weight: 15_f64,
        });
    ({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((2_usize))
        .write(Edge {
            u: 2,
            v: 3,
            weight: 4_f64,
        });
    ({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((3_usize))
        .write(Edge {
            u: 2,
            v: 0,
            weight: 6_f64,
        });
    ({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((4_usize))
        .write(Edge {
            u: 0,
            v: 3,
            weight: 5_f64,
        });
    let mut total_weight: f64 = ({ MSTKruskal_2(LvalueRef::bind(graph.as_pointer())) });
    assert!((total_weight == 19_f64));
    return 0;
}
impl Constructor<()> for Edge {
    fn construct(self: Ptr<Self>, __args: ()) {
        let () = __args;
        self.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}

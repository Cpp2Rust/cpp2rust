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
#[byte_size(16)]
pub struct Edge {
    #[offset(0)]
    pub u: i32,
    #[offset(4)]
    pub v: i32,
    #[offset(8)]
    pub weight: f64,
}
pub fn partition_0(arr: Ptr<Option<Value<Box<[Edge]>>>>, mut start: i32, mut end: i32) -> i32 {
    let pivot: Ptr<Edge> = ({ (*arr.upgrade().deref()).decay().offset((start as usize)) });
    let count: Value<i32> = Rc::new(RefCell::new(0));
    {
        let i: Value<i32> = Rc::new(RefCell::new((start + 1)));
        'loop_: while ((*i.borrow()) <= end) {
            'for_body: {
                if ({
                    ({
                        (*arr.upgrade().deref())
                            .decay()
                            .offset(({ ((*i.borrow()) as usize) }))
                    })
                    .with(|__s| __s.weight)
                } <= { pivot.with(|__s| __s.weight) })
                {
                    PrefixIncrement::prefix_increment((count.as_pointer()).bind_lvalue());
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    let mut pidx: i32 = (start + (*count.borrow()));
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
    let i: Value<i32> = Rc::new(RefCell::new(start));
    let j: Value<i32> = Rc::new(RefCell::new(end));
    'loop_: while ((*i.borrow()) < pidx) && ((*j.borrow()) > pidx) {
        'loop_: while ({
            ({
                (*arr.upgrade().deref())
                    .decay()
                    .offset(({ ((*i.borrow()) as usize) }))
            })
            .with(|__s| __s.weight)
        } <= { pivot.with(|__s| __s.weight) })
        {
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
        'loop_: while ({
            ({
                (*arr.upgrade().deref())
                    .decay()
                    .offset(({ ((*j.borrow()) as usize) }))
            })
            .with(|__s| __s.weight)
        } > { pivot.with(|__s| __s.weight) })
        {
            PrefixDecrement::prefix_decrement((j.as_pointer()).bind_lvalue());
        }
        if ((*i.borrow()) < pidx) && ((*j.borrow()) > pidx) {
            tmp = Edge {
                u: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .with(|__s| __s.u),
                v: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .with(|__s| __s.v),
                weight: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .with(|__s| __s.weight),
            };
            ({
                (*arr.upgrade().deref())
                    .decay()
                    .offset(({ ((*i.borrow()) as usize) }))
            })
            .write(Edge {
                u: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset(({ ((*j.borrow()) as usize) }))
                })
                .with(|__s| __s.u),
                v: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset(({ ((*j.borrow()) as usize) }))
                })
                .with(|__s| __s.v),
                weight: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset(({ ((*j.borrow()) as usize) }))
                })
                .with(|__s| __s.weight),
            });
            ({
                (*arr.upgrade().deref())
                    .decay()
                    .offset(({ ((*j.borrow()) as usize) }))
            })
            .write(Edge {
                u: tmp.u,
                v: tmp.v,
                weight: tmp.weight,
            });
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            PrefixDecrement::prefix_decrement((j.as_pointer()).bind_lvalue());
        }
    }
    return pidx;
}
pub fn quicksort_1(arr: Ptr<Option<Value<Box<[Edge]>>>>, mut start: i32, mut end: i32) {
    if (start >= end) {
        return;
    }
    let mut p: i32 = ({ partition_0((arr).clone(), start, end) });
    ({ quicksort_1((arr).clone(), start, (p - 1)) });
    ({ quicksort_1((arr).clone(), (p + 1), end) });
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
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
    pub fn makeSet(this: Ptr<Self>) {
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < this.with(|__s| __s.n)) {
                'for_body: {
                    this.with(|__s| __s.parent.clone())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                        .write({ (*i.borrow()) });
                    this.with(|__s| __s.rank.clone())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                        .write(1);
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
    }
    pub fn find(this: Ptr<Self>, mut x: i32) -> i32 {
        if ((this
            .with(|__s| __s.parent.clone())
            .decay()
            .offset((x as usize))
            .read())
            != x)
        {
            let __rhs = ({
                DisjointSet::find(
                    this.clone(),
                    (this
                        .with(|__s| __s.parent.clone())
                        .decay()
                        .offset((x as usize))
                        .read()),
                )
            });
            this.with(|__s| __s.parent.clone())
                .decay()
                .offset((x as usize))
                .write(__rhs);
        }
        return (this
            .with(|__s| __s.parent.clone())
            .decay()
            .offset((x as usize))
            .read());
    }
    pub fn merge(this: Ptr<Self>, mut x: i32, mut y: i32) {
        let mut xset: i32 = ({ DisjointSet::find(this.clone(), x) });
        let mut yset: i32 = ({ DisjointSet::find(this.clone(), y) });
        if (xset == yset) {
            return;
        }
        if ((this
            .with(|__s| __s.rank.clone())
            .decay()
            .offset((xset as usize))
            .read())
            < (this
                .with(|__s| __s.rank.clone())
                .decay()
                .offset((yset as usize))
                .read()))
        {
            this.with(|__s| __s.parent.clone())
                .decay()
                .offset((xset as usize))
                .write(yset);
        } else if ((this
            .with(|__s| __s.rank.clone())
            .decay()
            .offset((xset as usize))
            .read())
            > (this
                .with(|__s| __s.rank.clone())
                .decay()
                .offset((yset as usize))
                .read()))
        {
            this.with(|__s| __s.parent.clone())
                .decay()
                .offset((yset as usize))
                .write(xset);
        } else {
            this.with(|__s| __s.parent.clone())
                .decay()
                .offset((yset as usize))
                .write(xset);
            this.with(|__s| __s.rank.clone())
                .decay()
                .offset((xset as usize))
                .write(
                    ((this
                        .with(|__s| __s.rank.clone())
                        .decay()
                        .offset((xset as usize))
                        .read())
                        + 1),
                );
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, rank).write(None);
        field!(this, parent).write(None);
        field!(this, n).write(0_i32);
    }
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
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
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, edges).write(None);
        field!(this, V).write(0_i32);
        field!(this, E).write(0_i32);
    }
}
pub fn MSTKruskal_2(graph: Ptr<Graph>) -> f64 {
    ({ quicksort_1(field_ptr!(graph, edges), 0, (graph.with(|__s| __s.E) - 1)) });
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
    ({ DisjointSet::makeSet(set.as_pointer()) });
    let mut total_weight: f64 = 0_f64;
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ({ (*i.borrow()) } < { graph.with(|__s| __s.E) }) {
            'for_body: {
                let mut x: i32 = graph
                    .with(|__s| __s.edges.clone())
                    .decay()
                    .offset(({ ((*i.borrow()) as usize) }))
                    .with(|__s| __s.u);
                let mut y: i32 = graph
                    .with(|__s| __s.edges.clone())
                    .decay()
                    .offset(({ ((*i.borrow()) as usize) }))
                    .with(|__s| __s.v);
                let mut w: f64 = graph
                    .with(|__s| __s.edges.clone())
                    .decay()
                    .offset(({ ((*i.borrow()) as usize) }))
                    .with(|__s| __s.weight);
                if (({ DisjointSet::find(set.as_pointer(), x) })
                    != ({ DisjointSet::find(set.as_pointer(), y) }))
                {
                    ({ DisjointSet::merge(set.as_pointer(), x, y) });
                    total_weight += w;
                }
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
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
    { (*graph.borrow()).edges.clone() }
        .decay()
        .offset(0_usize)
        .write(Edge {
            u: 0,
            v: 1,
            weight: 10_f64,
        });
    { (*graph.borrow()).edges.clone() }
        .decay()
        .offset(1_usize)
        .write(Edge {
            u: 1,
            v: 3,
            weight: 15_f64,
        });
    { (*graph.borrow()).edges.clone() }
        .decay()
        .offset(2_usize)
        .write(Edge {
            u: 2,
            v: 3,
            weight: 4_f64,
        });
    { (*graph.borrow()).edges.clone() }
        .decay()
        .offset(3_usize)
        .write(Edge {
            u: 2,
            v: 0,
            weight: 6_f64,
        });
    { (*graph.borrow()).edges.clone() }
        .decay()
        .offset(4_usize)
        .write(Edge {
            u: 0,
            v: 3,
            weight: 5_f64,
        });
    let mut total_weight: f64 = ({ MSTKruskal_2(graph.as_pointer()) });
    assert!((total_weight == 19_f64));
    return 0;
}
pub fn __cpp2rust_init_globals() {}

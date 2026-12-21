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
    let pivot: Ptr<Edge> = ({
        (*arr.upgrade().deref())
            .decay()
            .offset((start as usize))
            .bind_lvalue()
    })
    .as_pointer();
    let mut count: i32 = 0;
    {
        let mut i: i32 = (start + 1);
        'loop_: while (i <= end) {
            'for_body: {
                if ({
                    ({
                        (*arr.upgrade().deref())
                            .decay()
                            .offset((i as usize))
                            .bind_lvalue()
                    })
                    .as_pointer()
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
        u: ({
            (*arr.upgrade().deref())
                .decay()
                .offset((pidx as usize))
                .bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.u),
        v: ({
            (*arr.upgrade().deref())
                .decay()
                .offset((pidx as usize))
                .bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.v),
        weight: ({
            (*arr.upgrade().deref())
                .decay()
                .offset((pidx as usize))
                .bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.weight),
    };
    ({
        (*arr.upgrade().deref())
            .decay()
            .offset((pidx as usize))
            .bind_lvalue()
    })
    .as_pointer()
    .write(Edge {
        u: ({
            (*arr.upgrade().deref())
                .decay()
                .offset((start as usize))
                .bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.u),
        v: ({
            (*arr.upgrade().deref())
                .decay()
                .offset((start as usize))
                .bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.v),
        weight: ({
            (*arr.upgrade().deref())
                .decay()
                .offset((start as usize))
                .bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.weight),
    });
    ({
        (*arr.upgrade().deref())
            .decay()
            .offset((start as usize))
            .bind_lvalue()
    })
    .as_pointer()
    .write(Edge {
        u: tmp.u,
        v: tmp.v,
        weight: tmp.weight,
    });
    let mut i: i32 = start;
    let mut j: i32 = end;
    'loop_: while (i < pidx) && (j > pidx) {
        'loop_: while ({
            ({
                (*arr.upgrade().deref())
                    .decay()
                    .offset((i as usize))
                    .bind_lvalue()
            })
            .as_pointer()
            .with(|__s| __s.weight)
        } <= { pivot.with(|__s| __s.weight) })
        {
            i.prefix_inc();
        }
        'loop_: while ({
            ({
                (*arr.upgrade().deref())
                    .decay()
                    .offset((j as usize))
                    .bind_lvalue()
            })
            .as_pointer()
            .with(|__s| __s.weight)
        } > { pivot.with(|__s| __s.weight) })
        {
            j.prefix_dec();
        }
        if (i < pidx) && (j > pidx) {
            tmp = Edge {
                u: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset((i as usize))
                        .bind_lvalue()
                })
                .as_pointer()
                .with(|__s| __s.u),
                v: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset((i as usize))
                        .bind_lvalue()
                })
                .as_pointer()
                .with(|__s| __s.v),
                weight: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset((i as usize))
                        .bind_lvalue()
                })
                .as_pointer()
                .with(|__s| __s.weight),
            };
            ({
                (*arr.upgrade().deref())
                    .decay()
                    .offset((i as usize))
                    .bind_lvalue()
            })
            .as_pointer()
            .write(Edge {
                u: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset((j as usize))
                        .bind_lvalue()
                })
                .as_pointer()
                .with(|__s| __s.u),
                v: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset((j as usize))
                        .bind_lvalue()
                })
                .as_pointer()
                .with(|__s| __s.v),
                weight: ({
                    (*arr.upgrade().deref())
                        .decay()
                        .offset((j as usize))
                        .bind_lvalue()
                })
                .as_pointer()
                .with(|__s| __s.weight),
            });
            ({
                (*arr.upgrade().deref())
                    .decay()
                    .offset((j as usize))
                    .bind_lvalue()
            })
            .as_pointer()
            .write(Edge {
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
    pub fn makeSet(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: i32 = 0;
            'loop_: while (i < this.with(|__s| __s.n)) {
                'for_body: {
                    ((this.with(|__s| __s.parent.clone()))
                        .decay()
                        .offset((i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .write(i);
                    ((this.with(|__s| __s.rank.clone()))
                        .decay()
                        .offset((i as usize))
                        .bind_lvalue())
                    .as_pointer()
                    .write(1);
                }
                i.postfix_inc();
            }
        }
    }
    pub fn find(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        if (((this.with(|__s| __s.parent.clone()))
            .decay()
            .offset((x as usize))
            .bind_lvalue()
            .read())
            != x)
        {
            let __rhs = ({
                DisjointSet::find(
                    LvalueRef::bind(this.clone()),
                    ((this.with(|__s| __s.parent.clone()))
                        .decay()
                        .offset((x as usize))
                        .bind_lvalue()
                        .read()),
                )
            });
            ((this.with(|__s| __s.parent.clone()))
                .decay()
                .offset((x as usize))
                .bind_lvalue())
            .as_pointer()
            .write(__rhs);
        }
        return ((this.with(|__s| __s.parent.clone()))
            .decay()
            .offset((x as usize))
            .bind_lvalue()
            .read());
    }
    pub fn merge(this: LvalueRef<Self>, mut x: i32, mut y: i32) {
        let this = this.as_pointer();
        let mut xset: i32 = ({ DisjointSet::find(LvalueRef::bind(this.clone()), x) });
        let mut yset: i32 = ({ DisjointSet::find(LvalueRef::bind(this.clone()), y) });
        if (xset == yset) {
            return;
        }
        if (((this.with(|__s| __s.rank.clone()))
            .decay()
            .offset((xset as usize))
            .bind_lvalue()
            .read())
            < ((this.with(|__s| __s.rank.clone()))
                .decay()
                .offset((yset as usize))
                .bind_lvalue()
                .read()))
        {
            ((this.with(|__s| __s.parent.clone()))
                .decay()
                .offset((xset as usize))
                .bind_lvalue())
            .as_pointer()
            .write(yset);
        } else if (((this.with(|__s| __s.rank.clone()))
            .decay()
            .offset((xset as usize))
            .bind_lvalue()
            .read())
            > ((this.with(|__s| __s.rank.clone()))
                .decay()
                .offset((yset as usize))
                .bind_lvalue()
                .read()))
        {
            ((this.with(|__s| __s.parent.clone()))
                .decay()
                .offset((yset as usize))
                .bind_lvalue())
            .as_pointer()
            .write(xset);
        } else {
            ((this.with(|__s| __s.parent.clone()))
                .decay()
                .offset((yset as usize))
                .bind_lvalue())
            .as_pointer()
            .write(xset);
            ((this.with(|__s| __s.rank.clone()))
                .decay()
                .offset((xset as usize))
                .bind_lvalue())
            .as_pointer()
            .write(
                (((this.with(|__s| __s.rank.clone()))
                    .decay()
                    .offset((xset as usize))
                    .bind_lvalue()
                    .read())
                    + 1),
            );
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<DisjointSet>) {
        let _a0 = _a0.as_pointer();
        field!(this, rank)
            .write(field!(_a0, rank).with_mut(|__v: &mut Option<Value<Box<[i32]>>>| __v.take()));
        field!(this, parent)
            .write(field!(_a0, parent).with_mut(|__v: &mut Option<Value<Box<[i32]>>>| __v.take()));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, rank).write(None);
        field!(this, parent).write(None);
        field!(this, n).write(0_i32);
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
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Graph>) {
        let _a0 = _a0.as_pointer();
        field!(this, edges)
            .write(field!(_a0, edges).with_mut(|__v: &mut Option<Value<Box<[Edge]>>>| __v.take()));
        field!(this, V).write({ (*_a0.upgrade().deref()).V });
        field!(this, E).write({ (*_a0.upgrade().deref()).E });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, edges).write(None);
        field!(this, V).write(0_i32);
        field!(this, E).write(0_i32);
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
    ({ DisjointSet::makeSet(LvalueRef::bind(set.as_pointer())) });
    let mut total_weight: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while ({ i } < { graph.with(|__s| __s.E) }) {
            'for_body: {
                let mut x: i32 = ((graph.with(|__s| __s.edges.clone()))
                    .decay()
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.u);
                let mut y: i32 = ((graph.with(|__s| __s.edges.clone()))
                    .decay()
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.v);
                let mut w: f64 = ((graph.with(|__s| __s.edges.clone()))
                    .decay()
                    .offset((i as usize))
                    .bind_lvalue())
                .as_pointer()
                .with(|__s| __s.weight);
                if (({ DisjointSet::find(LvalueRef::bind(set.as_pointer()), x) })
                    != ({ DisjointSet::find(LvalueRef::bind(set.as_pointer()), y) }))
                {
                    ({ DisjointSet::merge(LvalueRef::bind(set.as_pointer()), x, y) });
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
    (({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((0_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 0,
        v: 1,
        weight: 10_f64,
    });
    (({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((1_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 1,
        v: 3,
        weight: 15_f64,
    });
    (({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((2_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 2,
        v: 3,
        weight: 4_f64,
    });
    (({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((3_usize))
        .bind_lvalue())
    .as_pointer()
    .write(Edge {
        u: 2,
        v: 0,
        weight: 6_f64,
    });
    (({ (*graph.borrow()).edges.clone() })
        .decay()
        .offset((4_usize))
        .bind_lvalue())
    .as_pointer()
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
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}

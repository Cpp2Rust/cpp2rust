#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Edge {
    pub u: i32,
    pub v: i32,
    pub weight: f64,
}
pub unsafe fn partition_0(
    arr: LvalueRef<Option<Box<[Edge]>>>,
    mut start: i32,
    mut end: i32,
) -> i32 {
    let arr = (arr.as_ptr() as *mut Option<Box<[Edge]>>);
    let pivot: *mut Edge = &mut (*(((*arr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add((start as usize))
        .bind_lvalue())
    .as_ptr() as *mut Edge));
    let mut count: i32 = 0;
    {
        let mut i: i32 = ((start) + (1));
        'loop_: while ((i) <= (end)) {
            'for_body: {
                if (((*(((*arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .weight)
                    <= ((*pivot).weight))
                {
                    count.postfix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    let mut pidx: i32 = ((start) + (count));
    let mut tmp: Edge = Edge {
        u: (*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
            .add((pidx as usize))
            .bind_lvalue())
        .as_ptr() as *mut Edge))
            .u,
        v: (*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
            .add((pidx as usize))
            .bind_lvalue())
        .as_ptr() as *mut Edge))
            .v,
        weight: (*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
            .add((pidx as usize))
            .bind_lvalue())
        .as_ptr() as *mut Edge))
            .weight,
    };
    (*(((*arr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add((pidx as usize))
        .bind_lvalue())
    .as_ptr() as *mut Edge)) = Edge {
        u: (*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
            .add((start as usize))
            .bind_lvalue())
        .as_ptr() as *mut Edge))
            .u,
        v: (*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
            .add((start as usize))
            .bind_lvalue())
        .as_ptr() as *mut Edge))
            .v,
        weight: (*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
            .add((start as usize))
            .bind_lvalue())
        .as_ptr() as *mut Edge))
            .weight,
    };
    (*(((*arr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add((start as usize))
        .bind_lvalue())
    .as_ptr() as *mut Edge)) = Edge {
        u: tmp.u,
        v: tmp.v,
        weight: tmp.weight,
    };
    let mut i: i32 = start;
    let mut j: i32 = end;
    'loop_: while ((i) < (pidx)) && ((j) > (pidx)) {
        'loop_: while (((*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
            .add((i as usize))
            .bind_lvalue())
        .as_ptr() as *mut Edge))
            .weight)
            <= ((*pivot).weight))
        {
            i.prefix_inc();
        }
        'loop_: while (((*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
            .add((j as usize))
            .bind_lvalue())
        .as_ptr() as *mut Edge))
            .weight)
            > ((*pivot).weight))
        {
            j.prefix_dec();
        }
        if ((i) < (pidx)) && ((j) > (pidx)) {
            tmp = Edge {
                u: (*(((*arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .u,
                v: (*(((*arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .v,
                weight: (*(((*arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .weight,
            };
            (*(((*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add((i as usize))
                .bind_lvalue())
            .as_ptr() as *mut Edge)) = Edge {
                u: (*(((*arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((j as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .u,
                v: (*(((*arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((j as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .v,
                weight: (*(((*arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((j as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .weight,
            };
            (*(((*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add((j as usize))
                .bind_lvalue())
            .as_ptr() as *mut Edge)) = Edge {
                u: tmp.u,
                v: tmp.v,
                weight: tmp.weight,
            };
            i.postfix_inc();
            j.postfix_dec();
        }
    }
    return pidx;
}
pub unsafe fn quicksort_1(arr: LvalueRef<Option<Box<[Edge]>>>, mut start: i32, mut end: i32) {
    let arr = (arr.as_ptr() as *mut Option<Box<[Edge]>>);
    if ((start) >= (end)) {
        return;
    }
    let mut p: i32 = partition_0(LvalueRef::bind(arr), start, end);
    quicksort_1(LvalueRef::bind(arr), start, ((p) - (1)));
    quicksort_1(LvalueRef::bind(arr), ((p) + (1)), end);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct DisjointSet {
    pub rank: Option<Box<[i32]>>,
    pub parent: Option<Box<[i32]>>,
    pub n: i32,
}
impl DisjointSet {
    pub unsafe fn makeSet(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut DisjointSet);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).n)) {
                'for_body: {
                    (*((((*this).parent)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                        .add((i as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut i32)) = i;
                    (*((((*this).rank)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                        .add((i as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut i32)) = 1;
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn find(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut DisjointSet);
        if ((((*this).parent)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((x as usize))
            .bind_lvalue()
            .read())
            != (x))
        {
            (*((((*this).parent)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((x as usize))
                .bind_lvalue())
            .as_ptr() as *mut i32)) = ({
                let _x: i32 = (((*this).parent)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((x as usize))
                    .bind_lvalue()
                    .read());
                DisjointSet::find(LvalueRef::bind(this), _x)
            });
        }
        return (((*this).parent)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((x as usize))
            .bind_lvalue()
            .read());
    }
    pub unsafe fn merge(this: LvalueRef<Self>, mut x: i32, mut y: i32) {
        let this = (this.as_ptr() as *mut DisjointSet);
        let mut xset: i32 = DisjointSet::find(LvalueRef::bind(this), x);
        let mut yset: i32 = DisjointSet::find(LvalueRef::bind(this), y);
        if ((xset) == (yset)) {
            return;
        }
        if ((((*this).rank)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((xset as usize))
            .bind_lvalue()
            .read())
            < (((*this).rank)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((yset as usize))
                .bind_lvalue()
                .read()))
        {
            (*((((*this).parent)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((xset as usize))
                .bind_lvalue())
            .as_ptr() as *mut i32)) = yset;
        } else if ((((*this).rank)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((xset as usize))
            .bind_lvalue()
            .read())
            > (((*this).rank)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((yset as usize))
                .bind_lvalue()
                .read()))
        {
            (*((((*this).parent)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((yset as usize))
                .bind_lvalue())
            .as_ptr() as *mut i32)) = xset;
        } else {
            (*((((*this).parent)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((yset as usize))
                .bind_lvalue())
            .as_ptr() as *mut i32)) = xset;
            (*((((*this).rank)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((xset as usize))
                .bind_lvalue())
            .as_ptr() as *mut i32)) = ((((*this).rank)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((xset as usize))
                .bind_lvalue()
                .read())
                + (1));
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<DisjointSet>) {
        let _a0 = (_a0.as_ptr() as *mut DisjointSet);
        (&raw mut (*this).rank).write(((*_a0).rank).take());
        (&raw mut (*this).parent).write(((*_a0).parent).take());
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).rank).write(None);
        (&raw mut (*this).parent).write(None);
        (&raw mut (*this).n).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Graph {
    pub edges: Option<Box<[Edge]>>,
    pub V: i32,
    pub E: i32,
}
impl Graph {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Graph>) {
        let _a0 = (_a0.as_ptr() as *mut Graph);
        (&raw mut (*this).edges).write(((*_a0).edges).take());
        (&raw mut (*this).V).write((*_a0).V);
        (&raw mut (*this).E).write((*_a0).E);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).edges).write(None);
        (&raw mut (*this).V).write(0_i32);
        (&raw mut (*this).E).write(0_i32);
    }
}
pub unsafe fn MSTKruskal_2(graph: LvalueRef<Graph>) -> f64 {
    let graph = (graph.as_ptr() as *mut Graph);
    ({
        let _arr: *mut Option<Box<[Edge]>> = &mut (*graph).edges;
        let _end: i32 = (((*graph).E) - (1));
        quicksort_1(LvalueRef::bind(_arr), 0, _end)
    });
    let mut set: DisjointSet = DisjointSet {
        rank: Some(
            (0..((*graph).V as usize))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        ),
        parent: Some(
            (0..((*graph).V as usize))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        ),
        n: (*graph).V,
    };
    let _dtor_set = std::mem::DropGuard::new(&raw mut set, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    DisjointSet::makeSet(LvalueRef::bind(&raw mut set));
    let mut total_weight: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((*graph).E)) {
            'for_body: {
                let mut x: i32 = (*((((*graph).edges)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .u;
                let mut y: i32 = (*((((*graph).edges)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .v;
                let mut w: f64 = (*((((*graph).edges)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut Edge))
                    .weight;
                if ((DisjointSet::find(LvalueRef::bind(&raw mut set), x))
                    != (DisjointSet::find(LvalueRef::bind(&raw mut set), y)))
                {
                    DisjointSet::merge(LvalueRef::bind(&raw mut set), x, y);
                    total_weight += w;
                }
            }
            i.prefix_inc();
        }
    }
    return total_weight;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut V: i32 = 4;
    let mut E: i32 = 5;
    let mut graph: Graph = Graph {
        edges: Some(
            (0..(E as usize))
                .map(|_| <Edge>::default())
                .collect::<Box<[_]>>(),
        ),
        V: V,
        E: E,
    };
    let _dtor_graph = std::mem::DropGuard::new(&raw mut graph, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((graph.edges)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add((0_usize))
        .bind_lvalue())
    .as_ptr() as *mut Edge)) = Edge {
        u: 0,
        v: 1,
        weight: 10_f64,
    };
    (*(((graph.edges)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add((1_usize))
        .bind_lvalue())
    .as_ptr() as *mut Edge)) = Edge {
        u: 1,
        v: 3,
        weight: 15_f64,
    };
    (*(((graph.edges)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add((2_usize))
        .bind_lvalue())
    .as_ptr() as *mut Edge)) = Edge {
        u: 2,
        v: 3,
        weight: 4_f64,
    };
    (*(((graph.edges)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add((3_usize))
        .bind_lvalue())
    .as_ptr() as *mut Edge)) = Edge {
        u: 2,
        v: 0,
        weight: 6_f64,
    };
    (*(((graph.edges)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add((4_usize))
        .bind_lvalue())
    .as_ptr() as *mut Edge)) = Edge {
        u: 0,
        v: 3,
        weight: 5_f64,
    };
    let mut total_weight: f64 = MSTKruskal_2(LvalueRef::bind(&mut graph));
    assert!(((total_weight) == (19_f64)));
    return 0;
}
impl Constructor<()> for Edge {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

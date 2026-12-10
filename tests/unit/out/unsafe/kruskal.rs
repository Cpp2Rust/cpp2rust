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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Edge {
    pub u: i32,
    pub v: i32,
    pub weight: f64,
}
pub unsafe fn partition_0(arr: *mut Option<Box<[Edge]>>, mut start: i32, mut end: i32) -> i32 {
    let pivot: *mut Edge = &mut (*(*arr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add(({ start } as usize)));
    let mut count: i32 = 0;
    {
        let mut i: i32 = (({ start }) + (1));
        'loop_: while (({ i }) <= ({ end })) {
            'for_body: {
                if (({
                    (*(*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ i } as usize)))
                    .weight
                }) <= ({ (*pivot).weight }))
                {
                    count.postfix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    let mut pidx: i32 = (({ start }) + ({ count }));
    let mut tmp: Edge = Edge {
        u: {
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ pidx } as usize)))
            .u
        },
        v: {
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ pidx } as usize)))
            .v
        },
        weight: {
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ pidx } as usize)))
            .weight
        },
    };
    (*(*arr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add(({ pidx } as usize))) = Edge {
        u: {
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ start } as usize)))
            .u
        },
        v: {
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ start } as usize)))
            .v
        },
        weight: {
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ start } as usize)))
            .weight
        },
    };
    (*(*arr)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add(({ start } as usize))) = Edge {
        u: { tmp.u },
        v: { tmp.v },
        weight: { tmp.weight },
    };
    let mut i: i32 = { start };
    let mut j: i32 = { end };
    'loop_: while (({ i }) < ({ pidx })) && (({ j }) > ({ pidx })) {
        'loop_: while (({
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ i } as usize)))
            .weight
        }) <= ({ (*pivot).weight }))
        {
            i.prefix_inc();
        }
        'loop_: while (({
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ j } as usize)))
            .weight
        }) > ({ (*pivot).weight }))
        {
            j.prefix_dec();
        }
        if (({ i }) < ({ pidx })) && (({ j }) > ({ pidx })) {
            tmp = Edge {
                u: {
                    (*(*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ i } as usize)))
                    .u
                },
                v: {
                    (*(*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ i } as usize)))
                    .v
                },
                weight: {
                    (*(*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ i } as usize)))
                    .weight
                },
            };
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ i } as usize))) = Edge {
                u: {
                    (*(*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ j } as usize)))
                    .u
                },
                v: {
                    (*(*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ j } as usize)))
                    .v
                },
                weight: {
                    (*(*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ j } as usize)))
                    .weight
                },
            };
            (*(*arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                .add(({ j } as usize))) = Edge {
                u: { tmp.u },
                v: { tmp.v },
                weight: { tmp.weight },
            };
            i.postfix_inc();
            j.postfix_dec();
        }
    }
    return { pidx };
}
pub unsafe fn quicksort_1(arr: *mut Option<Box<[Edge]>>, mut start: i32, mut end: i32) {
    if (({ start }) >= ({ end })) {
        return;
    }
    let mut p: i32 = partition_0({ arr }, { start }, { end });
    quicksort_1({ arr }, { start }, (({ p }) - (1)));
    quicksort_1({ arr }, (({ p }) + (1)), { end });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct DisjointSet {
    pub rank: Option<Box<[i32]>>,
    pub parent: Option<Box<[i32]>>,
    pub n: i32,
}
impl DisjointSet {
    pub unsafe fn makeSet(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while (({ i }) < ({ (*this).n })) {
                'for_body: {
                    (*(*this)
                        .parent
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                        .add(({ i } as usize))) = { i };
                    (*(*this)
                        .rank
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                        .add(({ i } as usize))) = 1;
                }
                i.postfix_inc();
            }
        }
    }
    pub unsafe fn find(this: *mut Self, mut x: i32) -> i32 {
        if (({
            (*(*this)
                .parent
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ x } as usize)))
        }) != ({ x }))
        {
            (*(*this)
                .parent
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ x } as usize))) = ({
                let _x: i32 = {
                    (*(*this)
                        .parent
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                        .add(({ x } as usize)))
                };
                DisjointSet::find(this, _x)
            });
        }
        return {
            (*(*this)
                .parent
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ x } as usize)))
        };
    }
    pub unsafe fn merge(this: *mut Self, mut x: i32, mut y: i32) {
        let mut xset: i32 = DisjointSet::find(this, { x });
        let mut yset: i32 = DisjointSet::find(this, { y });
        if (({ xset }) == ({ yset })) {
            return;
        }
        if (({
            (*(*this)
                .rank
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ xset } as usize)))
        }) < ({
            (*(*this)
                .rank
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ yset } as usize)))
        })) {
            (*(*this)
                .parent
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ xset } as usize))) = { yset };
        } else if (({
            (*(*this)
                .rank
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ xset } as usize)))
        }) > ({
            (*(*this)
                .rank
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ yset } as usize)))
        })) {
            (*(*this)
                .parent
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ yset } as usize))) = { xset };
        } else {
            (*(*this)
                .parent
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ yset } as usize))) = { xset };
            (*(*this)
                .rank
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add(({ xset } as usize))) = (({
                (*(*this)
                    .rank
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add(({ xset } as usize)))
            }) + (1));
        }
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
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Graph {
    pub edges: Option<Box<[Edge]>>,
    pub V: i32,
    pub E: i32,
}
impl Graph {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).edges).write(None);
        (&raw mut (*this).V).write(0_i32);
        (&raw mut (*this).E).write(0_i32);
    }
}
pub unsafe fn MSTKruskal_2(graph: *mut Graph) -> f64 {
    ({
        let _arr: *mut Option<Box<[Edge]>> = &mut (*graph).edges;
        let _end: i32 = (({ (*graph).E }) - (1));
        quicksort_1(_arr, 0, _end)
    });
    let mut set: DisjointSet = DisjointSet {
        rank: Some(
            (0..({ (*graph).V } as usize))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        ),
        parent: Some(
            (0..({ (*graph).V } as usize))
                .map(|_| 0_i32)
                .collect::<Box<[_]>>(),
        ),
        n: { (*graph).V },
    };
    let _dtor_set =
        std::mem::DropGuard::new(&raw mut set, |__p| unsafe { Destructible::destroy(__p) });
    DisjointSet::makeSet(&raw mut set);
    let mut total_weight: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while (({ i }) < ({ (*graph).E })) {
            'for_body: {
                let mut x: i32 = {
                    (*(*graph)
                        .edges
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ i } as usize)))
                    .u
                };
                let mut y: i32 = {
                    (*(*graph)
                        .edges
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ i } as usize)))
                    .v
                };
                let mut w: f64 = {
                    (*(*graph)
                        .edges
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
                        .add(({ i } as usize)))
                    .weight
                };
                if ((DisjointSet::find(&raw mut set, { x }))
                    != (DisjointSet::find(&raw mut set, { y })))
                {
                    DisjointSet::merge(&raw mut set, { x }, { y });
                    total_weight += { w };
                }
            }
            i.prefix_inc();
        }
    }
    return { total_weight };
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
            (0..({ E } as usize))
                .map(|_| <Edge>::default())
                .collect::<Box<[_]>>(),
        ),
        V: { V },
        E: { E },
    };
    let _dtor_graph =
        std::mem::DropGuard::new(&raw mut graph, |__p| unsafe { Destructible::destroy(__p) });
    (*graph
        .edges
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add(0_usize)) = Edge {
        u: 0,
        v: 1,
        weight: 10_f64,
    };
    (*graph
        .edges
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add(1_usize)) = Edge {
        u: 1,
        v: 3,
        weight: 15_f64,
    };
    (*graph
        .edges
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add(2_usize)) = Edge {
        u: 2,
        v: 3,
        weight: 4_f64,
    };
    (*graph
        .edges
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add(3_usize)) = Edge {
        u: 2,
        v: 0,
        weight: 6_f64,
    };
    (*graph
        .edges
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut Edge)
        .add(4_usize)) = Edge {
        u: 0,
        v: 3,
        weight: 5_f64,
    };
    let mut total_weight: f64 = MSTKruskal_2(&mut graph);
    assert!((({ total_weight }) == (19_f64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

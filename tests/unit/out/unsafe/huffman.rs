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
pub struct MinHeapNode {
    pub data: libc::c_char,
    pub freq: i32,
    pub left: *mut MinHeapNode,
    pub right: *mut MinHeapNode,
}
impl MinHeapNode {
    pub unsafe fn IsLeaf(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const MinHeapNode);
        return (((*this).left).is_null()) && (((*this).right).is_null());
    }
}
pub unsafe fn Swap_0(a: LvalueRef<MinHeapNode>, b: LvalueRef<MinHeapNode>) {
    let a = (a.as_ptr() as *mut MinHeapNode);
    let b = (b.as_ptr() as *mut MinHeapNode);
    let mut t: MinHeapNode = MinHeapNode {
        data: (*a).data,
        freq: (*a).freq,
        left: (*a).left,
        right: (*a).right,
    };
    (*a) = MinHeapNode {
        data: (*b).data,
        freq: (*b).freq,
        left: (*b).left,
        right: (*b).right,
    };
    (*b) = MinHeapNode {
        data: t.data,
        freq: t.freq,
        left: t.left,
        right: t.right,
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct MinHeap {
    pub size: i32,
    pub capacity: i32,
    pub arr: Option<Box<[*mut MinHeapNode]>>,
    pub next: i32,
    pub alloc: Option<Box<[MinHeapNode]>>,
}
impl MinHeap {
    pub unsafe fn Alloc(
        this: LvalueRef<Self>,
        mut data: libc::c_char,
        mut freq: i32,
    ) -> *mut MinHeapNode {
        let this = (this.as_ptr() as *mut MinHeap);
        (*((((*this).alloc)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut MinHeapNode)
            .add(((*this).next as usize))
            .bind_lvalue())
        .as_ptr() as *mut MinHeapNode)) = MinHeapNode {
            data: data,
            freq: freq,
            left: std::ptr::null_mut(),
            right: std::ptr::null_mut(),
        };
        return (&mut (*((((*this).alloc)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut MinHeapNode)
            .add(((*this).next.postfix_inc() as usize))
            .bind_lvalue())
        .as_ptr() as *mut MinHeapNode)) as *mut MinHeapNode);
    }
    pub unsafe fn Heapify(this: LvalueRef<Self>, mut idx: i32) {
        let this = (this.as_ptr() as *mut MinHeap);
        let mut smallest: i32 = idx;
        let mut left: i32 = (((2) * (idx)) + (1));
        let mut right: i32 = (((2) * (idx)) + (2));
        if ((left) < ((*this).size))
            && (((*(((*this).arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| {
                    s.as_ptr() as *mut *mut MinHeapNode
                })
                .add((left as usize))
                .bind_lvalue()
                .read()))
            .freq)
                < ((*(((*this).arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| {
                        s.as_ptr() as *mut *mut MinHeapNode
                    })
                    .add((smallest as usize))
                    .bind_lvalue()
                    .read()))
                .freq))
        {
            smallest = left;
        }
        if ((right) < ((*this).size))
            && (((*(((*this).arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| {
                    s.as_ptr() as *mut *mut MinHeapNode
                })
                .add((right as usize))
                .bind_lvalue()
                .read()))
            .freq)
                < ((*(((*this).arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| {
                        s.as_ptr() as *mut *mut MinHeapNode
                    })
                    .add((smallest as usize))
                    .bind_lvalue()
                    .read()))
                .freq))
        {
            smallest = right;
        }
        if ((smallest) != (idx)) {
            ({
                let _a: *mut MinHeapNode = &mut (*(((*this).arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| {
                        s.as_ptr() as *mut *mut MinHeapNode
                    })
                    .add((smallest as usize))
                    .bind_lvalue()
                    .read()));
                let _b: *mut MinHeapNode = &mut (*(((*this).arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| {
                        s.as_ptr() as *mut *mut MinHeapNode
                    })
                    .add((idx as usize))
                    .bind_lvalue()
                    .read()));
                Swap_0(LvalueRef::bind(_a), LvalueRef::bind(_b))
            });
            MinHeap::Heapify(LvalueRef::bind(this), smallest);
        }
    }
    pub unsafe fn ExtractMin(this: LvalueRef<Self>) -> *mut MinHeapNode {
        let this = (this.as_ptr() as *mut MinHeap);
        let mut out: *mut MinHeapNode = (((*this).arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| {
                s.as_ptr() as *mut *mut MinHeapNode
            })
            .add((0_usize))
            .bind_lvalue()
            .read());
        (*this).size.prefix_dec();
        (*((((*this).arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| {
                s.as_ptr() as *mut *mut MinHeapNode
            })
            .add((0_usize))
            .bind_lvalue())
        .as_ptr() as *mut *mut MinHeapNode)) = (((*this).arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| {
                s.as_ptr() as *mut *mut MinHeapNode
            })
            .add(((*this).size as usize))
            .bind_lvalue()
            .read());
        MinHeap::Heapify(LvalueRef::bind(this), 0);
        return out;
    }
    pub unsafe fn Insert(this: LvalueRef<Self>, mut node: *mut MinHeapNode) {
        let this = (this.as_ptr() as *mut MinHeap);
        (*this).size.prefix_inc();
        let mut i: i32 = (((*this).size) - (1));
        'loop_: while ((i) != (0))
            && (((*node).freq)
                < ((*(((*this).arr)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| {
                        s.as_ptr() as *mut *mut MinHeapNode
                    })
                    .add(((((i) - (1)) / (2)) as usize))
                    .bind_lvalue()
                    .read()))
                .freq))
        {
            (*((((*this).arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| {
                    s.as_ptr() as *mut *mut MinHeapNode
                })
                .add((i as usize))
                .bind_lvalue())
            .as_ptr() as *mut *mut MinHeapNode)) = (((*this).arr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| {
                    s.as_ptr() as *mut *mut MinHeapNode
                })
                .add(((((i) - (1)) / (2)) as usize))
                .bind_lvalue()
                .read());
            i = (((i) - (1)) / (2));
        }
        (*((((*this).arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| {
                s.as_ptr() as *mut *mut MinHeapNode
            })
            .add((i as usize))
            .bind_lvalue())
        .as_ptr() as *mut *mut MinHeapNode)) = node;
    }
    pub unsafe fn Build(
        this: LvalueRef<Self>,
        data: LvalueRef<Option<Box<[libc::c_char]>>>,
        freq: LvalueRef<Option<Box<[i32]>>>,
        mut n: i32,
    ) {
        let this = (this.as_ptr() as *mut MinHeap);
        let data = (data.as_ptr() as *mut Option<Box<[libc::c_char]>>);
        let freq = (freq.as_ptr() as *mut Option<Box<[i32]>>);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*((((*this).arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| {
                            s.as_ptr() as *mut *mut MinHeapNode
                        })
                        .add(((*this).size.postfix_inc() as usize))
                        .bind_lvalue())
                    .as_ptr() as *mut *mut MinHeapNode)) = ({
                        let _data: libc::c_char = ((*data)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut libc::c_char)
                            .add((i as usize))
                            .bind_lvalue()
                            .read());
                        let _freq: i32 = ((*freq)
                            .as_deref()
                            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                            .add((i as usize))
                            .bind_lvalue()
                            .read());
                        MinHeap::Alloc(LvalueRef::bind(this), _data, _freq)
                    });
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = ((((*this).size) - (2)) / (2));
            'loop_: while ((i) >= (0)) {
                'for_body: {
                    MinHeap::Heapify(LvalueRef::bind(this), i);
                }
                i.prefix_dec();
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<MinHeap>) {
        let _a0 = (_a0.as_ptr() as *mut MinHeap);
        (&raw mut (*this).size).write((*_a0).size);
        (&raw mut (*this).capacity).write((*_a0).capacity);
        (&raw mut (*this).arr).write(((*_a0).arr).take());
        (&raw mut (*this).next).write((*_a0).next);
        (&raw mut (*this).alloc).write(((*_a0).alloc).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).size).write(0_i32);
        (&raw mut (*this).capacity).write(0_i32);
        (&raw mut (*this).arr).write(None);
        (&raw mut (*this).next).write(0_i32);
        (&raw mut (*this).alloc).write(None);
    }
}
pub unsafe fn AllocMinHeap_1(__return: *mut Option<Box<MinHeap>>, mut capacity: i32) {
    let mut minHeap: Option<Box<MinHeap>> = {
        temporary!(__tmp_0: MinHeap = ZeroInitialization::zero_init());
        Some(new_object::<MinHeap, _, _>((<RvalueRef<MinHeap>>::bind(
            temporary!(
                __tmp_0 = MinHeap {
                    size: 0,
                    capacity: capacity,
                    arr: Some(
                        (0..(capacity as usize))
                            .map(|_| std::ptr::null_mut())
                            .collect::<Box<[_]>>(),
                    ),
                    next: 0,
                    alloc: Some(
                        (0..(10000_usize))
                            .map(|_| <MinHeapNode>::default())
                            .collect::<Box<[_]>>(),
                    ),
                }
            ),
        ),)))
    };
    let _dtor_minHeap = DestroyGuard::new(&raw mut minHeap);
    __return.write((minHeap).take());
    return;
}
pub unsafe fn Huffman_2(
    __return: *mut Option<Box<MinHeap>>,
    data: LvalueRef<Option<Box<[libc::c_char]>>>,
    freq: LvalueRef<Option<Box<[i32]>>>,
    mut size: i32,
) {
    let data = (data.as_ptr() as *mut Option<Box<[libc::c_char]>>);
    let freq = (freq.as_ptr() as *mut Option<Box<[i32]>>);
    object!(minHeap, (Option<Box<MinHeap>>), |minHeap| AllocMinHeap_1(
        minHeap, size,
    ));
    MinHeap::Build(
        LvalueRef::bind(
            &raw mut (*(((minHeap)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const MinHeap as *mut MinHeap
                })
                .bind_lvalue())
            .as_ptr() as *mut MinHeap)),
        ),
        LvalueRef::bind(data),
        LvalueRef::bind(freq),
        size,
    );
    'loop_: while (((*(((minHeap)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| {
            v as *const MinHeap as *mut MinHeap
        })
        .bind_lvalue())
    .as_ptr() as *mut MinHeap))
        .size)
        != (1))
    {
        let mut left: *mut MinHeapNode = MinHeap::ExtractMin(LvalueRef::bind(
            &raw mut (*(((minHeap)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const MinHeap as *mut MinHeap
                })
                .bind_lvalue())
            .as_ptr() as *mut MinHeap)),
        ));
        let mut right: *mut MinHeapNode = MinHeap::ExtractMin(LvalueRef::bind(
            &raw mut (*(((minHeap)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const MinHeap as *mut MinHeap
                })
                .bind_lvalue())
            .as_ptr() as *mut MinHeap)),
        ));
        let mut top: *mut MinHeapNode = MinHeap::Alloc(
            LvalueRef::bind(
                &raw mut (*(((minHeap)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const MinHeap as *mut MinHeap
                    })
                    .bind_lvalue())
                .as_ptr() as *mut MinHeap)),
            ),
            ('$' as libc::c_char),
            (((*left).freq) + ((*right).freq)),
        );
        (*top).left = left;
        (*top).right = right;
        MinHeap::Insert(
            LvalueRef::bind(
                &raw mut (*(((minHeap)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const MinHeap as *mut MinHeap
                    })
                    .bind_lvalue())
                .as_ptr() as *mut MinHeap)),
            ),
            top,
        );
    }
    __return.write((minHeap).take());
    return;
}
pub unsafe fn CollectCode_3(
    arr: LvalueRef<Option<Box<[i32]>>>,
    mut top: i32,
    out: LvalueRef<Option<Box<[i32]>>>,
    next: LvalueRef<i32>,
) {
    let arr = (arr.as_ptr() as *mut Option<Box<[i32]>>);
    let out = (out.as_ptr() as *mut Option<Box<[i32]>>);
    let next = (next.as_ptr() as *mut i32);
    (*(((*out)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
        .add(((*next) as usize))
        .bind_lvalue())
    .as_ptr() as *mut i32)) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (top)) {
            'for_body: {
                (*(((*out)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add(((*next) as usize))
                    .bind_lvalue())
                .as_ptr() as *mut i32)) = (((*out)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add(((*next) as usize))
                    .bind_lvalue()
                    .read())
                    * (10));
                (*(((*out)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add(((*next) as usize))
                    .bind_lvalue())
                .as_ptr() as *mut i32)) = (((*out)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add(((*next) as usize))
                    .bind_lvalue()
                    .read())
                    + ((*arr)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                        .add((i as usize))
                        .bind_lvalue()
                        .read()));
            }
            i.prefix_inc();
        }
    }
    (*next).prefix_inc();
}
pub unsafe fn CollectCodes_4(
    mut root: *mut MinHeapNode,
    arr: LvalueRef<Option<Box<[i32]>>>,
    mut top: i32,
    out: LvalueRef<Option<Box<[i32]>>>,
    next: LvalueRef<i32>,
) {
    let arr = (arr.as_ptr() as *mut Option<Box<[i32]>>);
    let out = (out.as_ptr() as *mut Option<Box<[i32]>>);
    let next = (next.as_ptr() as *mut i32);
    if !(((*root).left).is_null()) {
        (*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((top as usize))
            .bind_lvalue())
        .as_ptr() as *mut i32)) = 0;
        CollectCodes_4(
            (*root).left,
            LvalueRef::bind(arr),
            ((top) + (1)),
            LvalueRef::bind(out),
            LvalueRef::bind(next),
        );
    }
    if !(((*root).right).is_null()) {
        (*(((*arr)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((top as usize))
            .bind_lvalue())
        .as_ptr() as *mut i32)) = 1;
        CollectCodes_4(
            (*root).right,
            LvalueRef::bind(arr),
            ((top) + (1)),
            LvalueRef::bind(out),
            LvalueRef::bind(next),
        );
    }
    if MinHeapNode::IsLeaf(LvalueRef::bind(&raw const (*(root).cast_const()))) {
        CollectCode_3(
            LvalueRef::bind(arr),
            top,
            LvalueRef::bind(out),
            LvalueRef::bind(next),
        );
    }
}
pub unsafe fn HuffmanCodes_5(
    __return: *mut Option<Box<[i32]>>,
    data: LvalueRef<Option<Box<[libc::c_char]>>>,
    freq: LvalueRef<Option<Box<[i32]>>>,
    mut size: i32,
) {
    let data = (data.as_ptr() as *mut Option<Box<[libc::c_char]>>);
    let freq = (freq.as_ptr() as *mut Option<Box<[i32]>>);
    object!(minHeap, (Option<Box<MinHeap>>), |minHeap| Huffman_2(
        minHeap,
        LvalueRef::bind(data),
        LvalueRef::bind(freq),
        size,
    ));
    let mut root: *mut MinHeapNode = MinHeap::ExtractMin(LvalueRef::bind(
        &raw mut (*(((minHeap)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const MinHeap as *mut MinHeap
            })
            .bind_lvalue())
        .as_ptr() as *mut MinHeap)),
    ));
    let mut arr: Option<Box<[i32]>> = Some((0..(100_usize)).map(|_| 0_i32).collect::<Box<[_]>>());
    let _dtor_arr = DestroyGuard::new(&raw mut arr);
    let mut out: Option<Box<[i32]>> = Some((0..(100_usize)).map(|_| 0_i32).collect::<Box<[_]>>());
    let _dtor_out = DestroyGuard::new(&raw mut out);
    let mut top: i32 = 0;
    let mut next: i32 = 0;
    CollectCodes_4(
        root,
        LvalueRef::bind(&mut arr),
        top,
        LvalueRef::bind(&mut out),
        LvalueRef::bind(&mut next),
    );
    __return.write((out).take());
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut size: i32 = 6;
    let mut arr1: [libc::c_char; 6] = [
        ('a' as libc::c_char),
        ('b' as libc::c_char),
        ('c' as libc::c_char),
        ('d' as libc::c_char),
        ('e' as libc::c_char),
        ('f' as libc::c_char),
    ];
    let mut arr2: [i32; 6] = [5, 9, 12, 13, 16, 45];
    let mut data: Option<Box<[libc::c_char]>> = Some(
        (0..(size as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[_]>>(),
    );
    let _dtor_data = DestroyGuard::new(&raw mut data);
    let mut freq: Option<Box<[i32]>> =
        Some((0..(size as usize)).map(|_| 0_i32).collect::<Box<[_]>>());
    let _dtor_freq = DestroyGuard::new(&raw mut freq);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (size)) {
            'for_body: {
                (*(((data)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut libc::c_char)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut libc::c_char)) = arr1[(i) as usize];
                (*(((freq)
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                    .add((i as usize))
                    .bind_lvalue())
                .as_ptr() as *mut i32)) = arr2[(i) as usize];
            }
            i.prefix_inc();
        }
    }
    object!(out, (Option<Box<[i32]>>), |out| HuffmanCodes_5(
        out,
        LvalueRef::bind(&mut data),
        LvalueRef::bind(&mut freq),
        size,
    ));
    assert!(
        ((((((((out)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
            .add((0_usize))
            .bind_lvalue()
            .read())
            == (0))
            && (((out)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((1_usize))
                .bind_lvalue()
                .read())
                == (100)))
            && (((out)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((2_usize))
                .bind_lvalue()
                .read())
                == (101)))
            && (((out)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((3_usize))
                .bind_lvalue()
                .read())
                == (1100)))
            && (((out)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((4_usize))
                .bind_lvalue()
                .read())
                == (1101)))
            && (((out)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                .add((5_usize))
                .bind_lvalue()
                .read())
                == (111)))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for MinHeap {
    unsafe fn construct_from(p: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            MinHeap::constructor_3(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Constructor<()> for MinHeapNode {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

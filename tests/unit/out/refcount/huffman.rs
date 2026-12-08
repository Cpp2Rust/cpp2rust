extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(24)]
pub struct MinHeapNode {
    #[offset(0)]
    pub data: i8,
    #[offset(4)]
    pub freq: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<MinHeapNode>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<MinHeapNode>,
}
impl MinHeapNode {
    pub fn IsLeaf(this: Ptr<Self>) -> bool {
        return ((this.with(|__s| __s.left.clone())).is_null())
            && ((this.with(|__s| __s.right.clone())).is_null());
    }
}
pub fn Swap_0(a: Ptr<MinHeapNode>, b: Ptr<MinHeapNode>) {
    let mut t: MinHeapNode = MinHeapNode {
        data: a.with(|__s| __s.data),
        freq: a.with(|__s| __s.freq),
        left: a.with(|__s| __s.left.clone()),
        right: a.with(|__s| __s.right.clone()),
    };
    a.write(MinHeapNode {
        data: b.with(|__s| __s.data),
        freq: b.with(|__s| __s.freq),
        left: b.with(|__s| __s.left.clone()),
        right: b.with(|__s| __s.right.clone()),
    });
    b.write(MinHeapNode {
        data: t.data,
        freq: t.freq,
        left: (t.left).clone(),
        right: (t.right).clone(),
    });
}
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
#[constructor(constructor_1)]
#[byte_size(32)]
pub struct MinHeap {
    #[offset(0)]
    pub size: i32,
    #[offset(4)]
    pub capacity: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub arr: Option<Value<Box<[Ptr<MinHeapNode>]>>>,
    #[offset(16)]
    pub next: i32,
    #[offset(24)]
    #[byte_size(8)]
    pub alloc: Option<Value<Box<[MinHeapNode]>>>,
}
impl MinHeap {
    pub fn Alloc(this: Ptr<Self>, mut data: i8, mut freq: i32) -> Ptr<MinHeapNode> {
        this.with(|__s| __s.alloc.clone())
            .decay()
            .offset((this.with(|__s| __s.next) as usize))
            .write(MinHeapNode {
                data: data,
                freq: freq,
                left: Ptr::<MinHeapNode>::null(),
                right: Ptr::<MinHeapNode>::null(),
            });
        return (this.with(|__s| __s.alloc.clone()).decay().offset(
            ({
                let __v: Value<i32> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                PostfixIncrement::postfix_increment(
                    __v.as_pointer(),
                    (field_ptr!(this, next)).bind_lvalue(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            } as usize),
        ));
    }
    pub fn Heapify(this: Ptr<Self>, mut idx: i32) {
        let mut smallest: i32 = idx;
        let mut left: i32 = ((2 * idx) + 1);
        let mut right: i32 = ((2 * idx) + 2);
        if (left < this.with(|__s| __s.size))
            && ((this
                .with(|__s| __s.arr.clone())
                .decay()
                .offset((left as usize))
                .read())
            .with(|__s| __s.freq)
                < (this
                    .with(|__s| __s.arr.clone())
                    .decay()
                    .offset((smallest as usize))
                    .read())
                .with(|__s| __s.freq))
        {
            smallest = left;
        }
        if (right < this.with(|__s| __s.size))
            && ((this
                .with(|__s| __s.arr.clone())
                .decay()
                .offset((right as usize))
                .read())
            .with(|__s| __s.freq)
                < (this
                    .with(|__s| __s.arr.clone())
                    .decay()
                    .offset((smallest as usize))
                    .read())
                .with(|__s| __s.freq))
        {
            smallest = right;
        }
        if (smallest != idx) {
            ({
                Swap_0(
                    (this
                        .with(|__s| __s.arr.clone())
                        .decay()
                        .offset((smallest as usize))
                        .read()),
                    (this
                        .with(|__s| __s.arr.clone())
                        .decay()
                        .offset((idx as usize))
                        .read()),
                )
            });
            ({ MinHeap::Heapify(this.clone(), smallest) });
        }
    }
    pub fn ExtractMin(this: Ptr<Self>) -> Ptr<MinHeapNode> {
        let mut out: Ptr<MinHeapNode> = (this
            .with(|__s| __s.arr.clone())
            .decay()
            .offset(0_usize)
            .read());
        PrefixDecrement::prefix_decrement((field_ptr!(this, size)).bind_lvalue());
        this.with(|__s| __s.arr.clone())
            .decay()
            .offset(0_usize)
            .write(
                (this
                    .with(|__s| __s.arr.clone())
                    .decay()
                    .offset((this.with(|__s| __s.size) as usize))
                    .read()),
            );
        ({ MinHeap::Heapify(this.clone(), 0) });
        return out;
    }
    pub fn Insert(this: Ptr<Self>, mut node: Ptr<MinHeapNode>) {
        PrefixIncrement::prefix_increment((field_ptr!(this, size)).bind_lvalue());
        let mut i: i32 = (this.with(|__s| __s.size) - 1);
        'loop_: while (i != 0)
            && ({ node.with(|__s| __s.freq) } < {
                (this
                    .with(|__s| __s.arr.clone())
                    .decay()
                    .offset((((i - 1) / 2) as usize))
                    .read())
                .with(|__s| __s.freq)
            })
        {
            this.with(|__s| __s.arr.clone())
                .decay()
                .offset((i as usize))
                .write(
                    (this
                        .with(|__s| __s.arr.clone())
                        .decay()
                        .offset((((i - 1) / 2) as usize))
                        .read()),
                );
            i = ((i - 1) / 2);
        }
        this.with(|__s| __s.arr.clone())
            .decay()
            .offset((i as usize))
            .write((node).clone());
    }
    pub fn Build(
        this: Ptr<Self>,
        data: Ptr<Option<Value<Box<[i8]>>>>,
        freq: Ptr<Option<Value<Box<[i32]>>>>,
        mut n: i32,
    ) {
        {
            let i: Value<i32> = Rc::new(RefCell::new(0));
            'loop_: while ((*i.borrow()) < n) {
                'for_body: {
                    let __rhs = ({
                        MinHeap::Alloc(
                            this.clone(),
                            (({
                                (*data.upgrade().deref())
                                    .decay()
                                    .offset(({ ((*i.borrow()) as usize) }))
                            })
                            .read()),
                            (({
                                (*freq.upgrade().deref())
                                    .decay()
                                    .offset(({ ((*i.borrow()) as usize) }))
                            })
                            .read()),
                        )
                    });
                    this.with(|__s| __s.arr.clone())
                        .decay()
                        .offset(
                            ({
                                let __v: Value<i32> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                PostfixIncrement::postfix_increment(
                                    __v.as_pointer(),
                                    (field_ptr!(this, size)).bind_lvalue(),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            } as usize),
                        )
                        .write(__rhs);
                }
                PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
            }
        }
        {
            let i: Value<i32> = Rc::new(RefCell::new(((this.with(|__s| __s.size) - 2) / 2)));
            'loop_: while ((*i.borrow()) >= 0) {
                'for_body: {
                    ({ MinHeap::Heapify(this.clone(), { (*i.borrow()) }) });
                }
                PrefixDecrement::prefix_decrement((i.as_pointer()).bind_lvalue());
            }
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, size).write(0_i32);
        field!(this, capacity).write(0_i32);
        field!(this, arr).write(None);
        field!(this, next).write(0_i32);
        field!(this, alloc).write(None);
    }
}
pub fn AllocMinHeap_1(__return: Ptr<Option<Value<MinHeap>>>, mut capacity: i32) {
    let mut minHeap: Option<Value<MinHeap>> = Some(Rc::new(RefCell::new(MinHeap {
        size: 0,
        capacity: capacity,
        arr: Some(Rc::new(RefCell::new(
            (0..(capacity as usize))
                .map(|_| Ptr::<MinHeapNode>::null())
                .collect::<Box<[_]>>(),
        ))),
        next: 0,
        alloc: Some(Rc::new(RefCell::new(
            (0..10000_usize)
                .map(|_| <MinHeapNode>::default())
                .collect::<Box<[_]>>(),
        ))),
    })));
    __return.write(minHeap.take());
    return;
}
pub fn Huffman_2(
    __return: Ptr<Option<Value<MinHeap>>>,
    data: Ptr<Option<Value<Box<[i8]>>>>,
    freq: Ptr<Option<Value<Box<[i32]>>>>,
    mut size: i32,
) {
    object!(minHeap, Option<Value<MinHeap>>, |minHeap| ({
        AllocMinHeap_1(minHeap.clone(), size)
    }));
    ({
        MinHeap::Build(
            ({ (*minHeap.borrow()).as_pointer() }),
            (data).clone(),
            (freq).clone(),
            size,
        )
    });
    'loop_: while (({ (*minHeap.borrow()).as_pointer() }).with(|__s| (__s).size) != 1) {
        let mut left: Ptr<MinHeapNode> =
            ({ MinHeap::ExtractMin(({ (*minHeap.borrow()).as_pointer() })) });
        let mut right: Ptr<MinHeapNode> =
            ({ MinHeap::ExtractMin(({ (*minHeap.borrow()).as_pointer() })) });
        let mut top: Ptr<MinHeapNode> = ({
            MinHeap::Alloc(
                ({ (*minHeap.borrow()).as_pointer() }),
                ('$' as i8),
                ({ left.with(|__s| __s.freq) } + { right.with(|__s| __s.freq) }),
            )
        });
        field!(top, left).write((left).clone());
        field!(top, right).write((right).clone());
        ({ MinHeap::Insert(({ (*minHeap.borrow()).as_pointer() }), (top).clone()) });
    }
    __return.write((*minHeap.borrow_mut()).take());
    return;
}
pub fn CollectCode_3(
    arr: Ptr<Option<Value<Box<[i32]>>>>,
    mut top: i32,
    out: Ptr<Option<Value<Box<[i32]>>>>,
    next: Ptr<i32>,
) {
    ({
        (*out.upgrade().deref())
            .decay()
            .offset(((next.read()) as usize))
    })
    .write(0);
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < top) {
            'for_body: {
                ({
                    (*out.upgrade().deref())
                        .decay()
                        .offset(((next.read()) as usize))
                })
                .write(
                    ((({
                        (*out.upgrade().deref())
                            .decay()
                            .offset(((next.read()) as usize))
                    })
                    .read())
                        * 10),
                );
                ({
                    (*out.upgrade().deref())
                        .decay()
                        .offset(((next.read()) as usize))
                })
                .write(
                    ({
                        (({
                            (*out.upgrade().deref())
                                .decay()
                                .offset(((next.read()) as usize))
                        })
                        .read())
                    } + {
                        (({
                            (*arr.upgrade().deref())
                                .decay()
                                .offset(({ ((*i.borrow()) as usize) }))
                        })
                        .read())
                    }),
                );
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    PrefixIncrement::prefix_increment(((next).clone()).bind_lvalue());
}
pub fn CollectCodes_4(
    mut root: Ptr<MinHeapNode>,
    arr: Ptr<Option<Value<Box<[i32]>>>>,
    mut top: i32,
    out: Ptr<Option<Value<Box<[i32]>>>>,
    next: Ptr<i32>,
) {
    if !((root.with(|__s| __s.left.clone())).is_null()) {
        ({ (*arr.upgrade().deref()).decay().offset((top as usize)) }).write(0);
        ({
            CollectCodes_4(
                root.with(|__s| __s.left.clone()),
                (arr).clone(),
                (top + 1),
                (out).clone(),
                (next).clone(),
            )
        });
    }
    if !((root.with(|__s| __s.right.clone())).is_null()) {
        ({ (*arr.upgrade().deref()).decay().offset((top as usize)) }).write(1);
        ({
            CollectCodes_4(
                root.with(|__s| __s.right.clone()),
                (arr).clone(),
                (top + 1),
                (out).clone(),
                (next).clone(),
            )
        });
    }
    if ({ MinHeapNode::IsLeaf((root).clone()) }) {
        ({ CollectCode_3((arr).clone(), top, (out).clone(), (next).clone()) });
    }
}
pub fn HuffmanCodes_5(
    __return: Ptr<Option<Value<Box<[i32]>>>>,
    data: Ptr<Option<Value<Box<[i8]>>>>,
    freq: Ptr<Option<Value<Box<[i32]>>>>,
    mut size: i32,
) {
    object!(minHeap, Option<Value<MinHeap>>, |minHeap| ({
        Huffman_2(minHeap.clone(), (data).clone(), (freq).clone(), size)
    }));
    let mut root: Ptr<MinHeapNode> =
        ({ MinHeap::ExtractMin(({ (*minHeap.borrow()).as_pointer() })) });
    let arr: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..100_usize).map(|_| 0_i32).collect::<Box<[_]>>(),
    )))));
    let out: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..100_usize).map(|_| 0_i32).collect::<Box<[_]>>(),
    )))));
    let mut top: i32 = 0;
    let next: Value<i32> = Rc::new(RefCell::new(0));
    ({
        CollectCodes_4(
            (root).clone(),
            arr.as_pointer(),
            top,
            out.as_pointer(),
            next.as_pointer(),
        )
    });
    __return.write((*out.borrow_mut()).take());
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut size: i32 = 6;
    let mut arr1: [i8; 6] = [
        ('a' as i8),
        ('b' as i8),
        ('c' as i8),
        ('d' as i8),
        ('e' as i8),
        ('f' as i8),
    ];
    let mut arr2: [i32; 6] = [5, 9, 12, 13, 16, 45];
    let data: Value<Option<Value<Box<[i8]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(size as usize)).map(|_| 0_i8).collect::<Box<[_]>>(),
    )))));
    let freq: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(
        RefCell::new((0..(size as usize)).map(|_| 0_i32).collect::<Box<[_]>>()),
    ))));
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < size) {
            'for_body: {
                ({
                    (*data.borrow())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .write({ arr1[(*i.borrow()) as usize] });
                ({
                    (*freq.borrow())
                        .decay()
                        .offset(({ ((*i.borrow()) as usize) }))
                })
                .write({ arr2[(*i.borrow()) as usize] });
            }
            PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue());
        }
    }
    object!(out, Option<Value<Box<[i32]>>>, |out| ({
        HuffmanCodes_5(out.clone(), data.as_pointer(), freq.as_pointer(), size)
    }));
    assert!(
        ((((((({ (*out.borrow()).decay().offset(0_usize) }).read()) == 0)
            && ((({ (*out.borrow()).decay().offset(1_usize) }).read()) == 100))
            && ((({ (*out.borrow()).decay().offset(2_usize) }).read()) == 101))
            && ((({ (*out.borrow()).decay().offset(3_usize) }).read()) == 1100))
            && ((({ (*out.borrow()).decay().offset(4_usize) }).read()) == 1101))
            && ((({ (*out.borrow()).decay().offset(5_usize) }).read()) == 111)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}

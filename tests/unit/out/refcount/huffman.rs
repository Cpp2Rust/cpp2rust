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
#[derive(Clone, CppRecord, VaArg, Trivial)]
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
    pub fn IsLeaf(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.left.clone())).is_null())
            && ((this.with(|__s| __s.right.clone())).is_null());
    }
}
pub fn Swap_0(a: LvalueRef<MinHeapNode>, b: LvalueRef<MinHeapNode>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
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
    pub fn Alloc(this: LvalueRef<Self>, mut data: i8, mut freq: i32) -> Ptr<MinHeapNode> {
        let this = this.as_pointer();
        (field_ptr!(this, alloc))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[MinHeapNode]>>>| __p.decay())
            .offset((this.with(|__s| __s.next) as usize))
            .write(MinHeapNode {
                data: data,
                freq: freq,
                left: Ptr::<MinHeapNode>::null(),
                right: Ptr::<MinHeapNode>::null(),
            });
        return ((field_ptr!(this, alloc))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[MinHeapNode]>>>| __p.decay())
            .offset((field!(this, next).with_mut(|__v| __v.postfix_inc()) as usize)));
    }
    pub fn Heapify(this: LvalueRef<Self>, mut idx: i32) {
        let this = this.as_pointer();
        let mut smallest: i32 = idx;
        let mut left: i32 = ((2 * idx) + 1);
        let mut right: i32 = ((2 * idx) + 2);
        if (left < this.with(|__s| __s.size))
            && (((field_ptr!(this, arr))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                .offset((left as usize))
                .read())
            .with(|__s| __s.freq)
                < ((field_ptr!(this, arr))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                    .offset((smallest as usize))
                    .read())
                .with(|__s| __s.freq))
        {
            smallest = left;
        }
        if (right < this.with(|__s| __s.size))
            && (((field_ptr!(this, arr))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                .offset((right as usize))
                .read())
            .with(|__s| __s.freq)
                < ((field_ptr!(this, arr))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                    .offset((smallest as usize))
                    .read())
                .with(|__s| __s.freq))
        {
            smallest = right;
        }
        if (smallest != idx) {
            ({
                Swap_0(
                    LvalueRef::bind(
                        ((field_ptr!(this, arr))
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                            .offset((smallest as usize))
                            .read()),
                    ),
                    LvalueRef::bind(
                        ((field_ptr!(this, arr))
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                            .offset((idx as usize))
                            .read()),
                    ),
                )
            });
            ({ MinHeap::Heapify(LvalueRef::bind(this.clone()), smallest) });
        }
    }
    pub fn ExtractMin(this: LvalueRef<Self>) -> Ptr<MinHeapNode> {
        let this = this.as_pointer();
        let mut out: Ptr<MinHeapNode> = ((field_ptr!(this, arr))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
            .offset((0_usize))
            .read());
        field!(this, size).with_mut(|__v| {
            __v.prefix_dec();
        });
        (field_ptr!(this, arr))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
            .offset((0_usize))
            .write(
                ((field_ptr!(this, arr))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                    .offset((this.with(|__s| __s.size) as usize))
                    .read()),
            );
        ({ MinHeap::Heapify(LvalueRef::bind(this.clone()), 0) });
        return out;
    }
    pub fn Insert(this: LvalueRef<Self>, mut node: Ptr<MinHeapNode>) {
        let this = this.as_pointer();
        field!(this, size).with_mut(|__v| {
            __v.prefix_inc();
        });
        let mut i: i32 = (this.with(|__s| __s.size) - 1);
        'loop_: while (i != 0)
            && ({ node.with(|__s| __s.freq) } < {
                ((field_ptr!(this, arr))
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                    .offset((((i - 1) / 2) as usize))
                    .read())
                .with(|__s| __s.freq)
            })
        {
            (field_ptr!(this, arr))
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                .offset((i as usize))
                .write(
                    ((field_ptr!(this, arr))
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                        .offset((((i - 1) / 2) as usize))
                        .read()),
                );
            i = ((i - 1) / 2);
        }
        (field_ptr!(this, arr))
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
            .offset((i as usize))
            .write((node).clone());
    }
    pub fn Build(
        this: LvalueRef<Self>,
        data: LvalueRef<Option<Value<Box<[i8]>>>>,
        freq: LvalueRef<Option<Value<Box<[i32]>>>>,
        mut n: i32,
    ) {
        let this = this.as_pointer();
        let data = data.as_pointer();
        let freq = freq.as_pointer();
        {
            let mut i: i32 = 0;
            'loop_: while (i < n) {
                'for_body: {
                    let __rhs = ({
                        MinHeap::Alloc(
                            LvalueRef::bind(this.clone()),
                            (((data).clone())
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Box<[i8]>>>| __p.decay())
                                .offset((i as usize))
                                .read()),
                            (((freq).clone())
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                                .offset((i as usize))
                                .read()),
                        )
                    });
                    (field_ptr!(this, arr))
                        .bind_lvalue_const()
                        .as_pointer()
                        .with(|__p: &Option<Value<Box<[Ptr<MinHeapNode>]>>>| __p.decay())
                        .offset((field!(this, size).with_mut(|__v| __v.postfix_inc()) as usize))
                        .write(__rhs);
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = ((this.with(|__s| __s.size) - 2) / 2);
            'loop_: while (i >= 0) {
                'for_body: {
                    ({ MinHeap::Heapify(LvalueRef::bind(this.clone()), i) });
                }
                i.prefix_dec();
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<MinHeap>) {
        let _a0 = _a0.as_pointer();
        field!(this, size).write({ (*_a0.upgrade().deref()).size });
        field!(this, capacity).write({ (*_a0.upgrade().deref()).capacity });
        field!(this, arr).write(
            field!(_a0, arr)
                .with_mut(|__v: &mut Option<Value<Box<[Ptr<MinHeapNode>]>>>| __v.take()),
        );
        field!(this, next).write({ (*_a0.upgrade().deref()).next });
        field!(this, alloc).write(
            field!(_a0, alloc).with_mut(|__v: &mut Option<Value<Box<[MinHeapNode]>>>| __v.take()),
        );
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
    let minHeap: Value<Option<Value<MinHeap>>> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<MinHeap > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Some(new_object::<MinHeap, _, _>((<RvalueRef<MinHeap>>::bind(
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(MinHeap {
                    size: 0,
                    capacity: capacity,
                    arr: Some(Rc::new(RefCell::new(
                        (0..(capacity as usize))
                            .map(|_| Ptr::<MinHeapNode>::null())
                            .collect::<Box<[_]>>(),
                    ))),
                    next: 0,
                    alloc: Some(Rc::new(RefCell::new(
                        (0..(10000_usize))
                            .map(|_| <MinHeapNode>::default())
                            .collect::<Box<[_]>>(),
                    ))),
                }))
            ),
        ),)))
    }));
    let _dtor_minHeap = DestroyGuard::new(&minHeap);
    __return.write((*minHeap.borrow_mut()).take());
    return;
}
pub fn Huffman_2(
    __return: Ptr<Option<Value<MinHeap>>>,
    data: LvalueRef<Option<Value<Box<[i8]>>>>,
    freq: LvalueRef<Option<Value<Box<[i32]>>>>,
    mut size: i32,
) {
    let data = data.as_pointer();
    let freq = freq.as_pointer();
    object!(minHeap, (Option<Value<MinHeap>>), |minHeap| ({
        AllocMinHeap_1(minHeap.clone(), size)
    }));
    ({
        MinHeap::Build(
            LvalueRef::bind(({ (*minHeap.borrow()).as_pointer() })),
            LvalueRef::bind((data).clone()),
            LvalueRef::bind((freq).clone()),
            size,
        )
    });
    'loop_: while (({ (*minHeap.borrow()).as_pointer() }).with(|__s| (__s).size) != 1) {
        let mut left: Ptr<MinHeapNode> =
            ({ MinHeap::ExtractMin(LvalueRef::bind(({ (*minHeap.borrow()).as_pointer() }))) });
        let mut right: Ptr<MinHeapNode> =
            ({ MinHeap::ExtractMin(LvalueRef::bind(({ (*minHeap.borrow()).as_pointer() }))) });
        let mut top: Ptr<MinHeapNode> = ({
            MinHeap::Alloc(
                LvalueRef::bind(({ (*minHeap.borrow()).as_pointer() })),
                ('$' as i8),
                ({ left.with(|__s| __s.freq) } + { right.with(|__s| __s.freq) }),
            )
        });
        field!(top, left).write((left).clone());
        field!(top, right).write((right).clone());
        ({
            MinHeap::Insert(
                LvalueRef::bind(({ (*minHeap.borrow()).as_pointer() })),
                (top).clone(),
            )
        });
    }
    __return.write((*minHeap.borrow_mut()).take());
    return;
}
pub fn CollectCode_3(
    arr: LvalueRef<Option<Value<Box<[i32]>>>>,
    mut top: i32,
    out: LvalueRef<Option<Value<Box<[i32]>>>>,
    next: LvalueRef<i32>,
) {
    let arr = arr.as_pointer();
    let out = out.as_pointer();
    let next = next.as_pointer();
    ((out).clone())
        .bind_lvalue_const()
        .as_pointer()
        .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
        .offset(((next.read()) as usize))
        .write(0);
    {
        let mut i: i32 = 0;
        'loop_: while (i < top) {
            'for_body: {
                ((out).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                    .offset(((next.read()) as usize))
                    .write(
                        ((((out).clone())
                            .bind_lvalue_const()
                            .as_pointer()
                            .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                            .offset(((next.read()) as usize))
                            .read())
                            * 10),
                    );
                ((out).clone())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                    .offset(((next.read()) as usize))
                    .write(
                        ({
                            (((out).clone())
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                                .offset(((next.read()) as usize))
                                .read())
                        } + {
                            (((arr).clone())
                                .bind_lvalue_const()
                                .as_pointer()
                                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                                .offset((i as usize))
                                .read())
                        }),
                    );
            }
            i.prefix_inc();
        }
    }
    next.with_mut(|__v| {
        __v.prefix_inc();
    });
}
pub fn CollectCodes_4(
    mut root: Ptr<MinHeapNode>,
    arr: LvalueRef<Option<Value<Box<[i32]>>>>,
    mut top: i32,
    out: LvalueRef<Option<Value<Box<[i32]>>>>,
    next: LvalueRef<i32>,
) {
    let arr = arr.as_pointer();
    let out = out.as_pointer();
    let next = next.as_pointer();
    if !((root.with(|__s| __s.left.clone())).is_null()) {
        ((arr).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
            .offset((top as usize))
            .write(0);
        ({
            CollectCodes_4(
                root.with(|__s| __s.left.clone()),
                LvalueRef::bind((arr).clone()),
                (top + 1),
                LvalueRef::bind((out).clone()),
                LvalueRef::bind((next).clone()),
            )
        });
    }
    if !((root.with(|__s| __s.right.clone())).is_null()) {
        ((arr).clone())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
            .offset((top as usize))
            .write(1);
        ({
            CollectCodes_4(
                root.with(|__s| __s.right.clone()),
                LvalueRef::bind((arr).clone()),
                (top + 1),
                LvalueRef::bind((out).clone()),
                LvalueRef::bind((next).clone()),
            )
        });
    }
    if ({ MinHeapNode::IsLeaf(LvalueRef::bind((root).clone())) }) {
        ({
            CollectCode_3(
                LvalueRef::bind((arr).clone()),
                top,
                LvalueRef::bind((out).clone()),
                LvalueRef::bind((next).clone()),
            )
        });
    }
}
pub fn HuffmanCodes_5(
    __return: Ptr<Option<Value<Box<[i32]>>>>,
    data: LvalueRef<Option<Value<Box<[i8]>>>>,
    freq: LvalueRef<Option<Value<Box<[i32]>>>>,
    mut size: i32,
) {
    let data = data.as_pointer();
    let freq = freq.as_pointer();
    object!(minHeap, (Option<Value<MinHeap>>), |minHeap| ({
        Huffman_2(
            minHeap.clone(),
            LvalueRef::bind((data).clone()),
            LvalueRef::bind((freq).clone()),
            size,
        )
    }));
    let mut root: Ptr<MinHeapNode> =
        ({ MinHeap::ExtractMin(LvalueRef::bind(({ (*minHeap.borrow()).as_pointer() }))) });
    let arr: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(100_usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )))));
    let _dtor_arr = DestroyGuard::new(&arr);
    let out: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(RefCell::new(
        (0..(100_usize)).map(|_| 0_i32).collect::<Box<[_]>>(),
    )))));
    let _dtor_out = DestroyGuard::new(&out);
    let mut top: i32 = 0;
    let next: Value<i32> = Rc::new(RefCell::new(0));
    ({
        CollectCodes_4(
            (root).clone(),
            LvalueRef::bind(arr.as_pointer()),
            top,
            LvalueRef::bind(out.as_pointer()),
            LvalueRef::bind(next.as_pointer()),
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
    let _dtor_data = DestroyGuard::new(&data);
    let freq: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(
        RefCell::new((0..(size as usize)).map(|_| 0_i32).collect::<Box<[_]>>()),
    ))));
    let _dtor_freq = DestroyGuard::new(&freq);
    {
        let mut i: i32 = 0;
        'loop_: while (i < size) {
            'for_body: {
                (data.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i8]>>>| __p.decay())
                    .offset((i as usize))
                    .write(arr1[(i) as usize]);
                (freq.as_pointer())
                    .bind_lvalue_const()
                    .as_pointer()
                    .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                    .offset((i as usize))
                    .write(arr2[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    object!(out, (Option<Value<Box<[i32]>>>), |out| ({
        HuffmanCodes_5(
            out.clone(),
            LvalueRef::bind(data.as_pointer()),
            LvalueRef::bind(freq.as_pointer()),
            size,
        )
    }));
    assert!(
        ((((((((out.as_pointer())
            .bind_lvalue_const()
            .as_pointer()
            .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
            .offset((0_usize))
            .read())
            == 0)
            && (((out.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((1_usize))
                .read())
                == 100))
            && (((out.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((2_usize))
                .read())
                == 101))
            && (((out.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((3_usize))
                .read())
                == 1100))
            && (((out.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((4_usize))
                .read())
                == 1101))
            && (((out.as_pointer())
                .bind_lvalue_const()
                .as_pointer()
                .with(|__p: &Option<Value<Box<[i32]>>>| __p.decay())
                .offset((5_usize))
                .read())
                == 111))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for MinHeap {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            MinHeap::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl Constructor<()> for MinHeapNode {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}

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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Chunk {
    #[offset(0)]
    pub data: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Writer {
    #[offset(0)]
    #[byte_size(8)]
    pub output: Ptr<CxxVector<Chunk>>,
    #[offset(8)]
    #[byte_size(4)]
    pub chunk: Chunk,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct JPEGData {
    #[offset(0)]
    #[byte_size(24)]
    pub com_data: CxxVector<CxxVector<u8>>,
    #[offset(24)]
    #[byte_size(24)]
    pub app_data: CxxVector<CxxVector<u8>>,
}
impl JPEGData {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, com_data)));
        DefaultConstructible::default_constructor((field_ptr!(this, app_data)));
    }
}
pub fn push_param_0(mut dest: Ptr<CxxVector<CxxVector<u8>>>) {
    {
        temporary!(__tmp_0: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            ((dest).clone()).bind_lvalue(),
            ({
                temporary!(
                    __tmp_0,
                    DefaultConstructible::default_constructor((__tmp_0.as_pointer()))
                );
                __tmp_0.as_pointer()
            })
            .bind_rvalue(),
        )
    };
}
pub fn push_local_from_field_1(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<CxxVector<CxxVector<u8>>> = Ptr::<CxxVector<CxxVector<u8>>>::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    {
        temporary!(__tmp_1: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            ((dest).clone()).bind_lvalue(),
            ({
                temporary!(__tmp_1, {
                    DefaultConstructible::default_constructor((__tmp_1.as_pointer()));
                    CxxVector::insert_iterators(
                        (__tmp_1.as_pointer()).bind_lvalue(),
                        CxxVector::end((__tmp_1.as_pointer()).bind_lvalue()),
                        head.decay(),
                        head.decay().offset((3) as isize),
                        |__dst, __src| {
                            let (__return, (__arg0,)) = (__dst, (__src,));
                            __return.write((__arg0.read()));
                        },
                    );
                });
                __tmp_1.as_pointer()
            })
            .bind_rvalue(),
        )
    };
}
pub fn shrink_through_ptr_2(mut comps: Ptr<CxxVector<Chunk>>) {
    CxxVector::shrink_to_fit(((comps).clone()).bind_lvalue());
}
pub fn nested_push_move_3(mut bw: Ptr<Writer>) {
    CxxVector::push_back_rvalue(
        (bw.with(|__s| __s.output.clone())).bind_lvalue(),
        (field_ptr!(bw, chunk)).bind_rvalue(),
    );
}
pub fn emplace_local_from_field_4(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<CxxVector<CxxVector<u8>>> = Ptr::<CxxVector<CxxVector<u8>>>::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    {
        temporary!(__tmp_2: Ptr< u8 > );
        {
            let __init: Value<CxxVector<u8>> = Rc::new(RefCell::new({
                let __v: Value<CxxVector<u8>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    DefaultConstructible::default_constructor((__v.as_pointer()));
                    CxxVector::insert_iterators(
                        (__v.as_pointer()).bind_lvalue(),
                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                        head.decay(),
                        (*{
                            temporary!(__tmp_2 = head.decay().offset((3) as isize));
                            &mut __tmp_2
                        })
                        .clone(),
                        |__dst, __src| {
                            let (__return, (__arg0,)) = (__dst, (__src,));
                            __return.write((__arg0.read()));
                        },
                    );
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((dest).clone()).bind_lvalue(),
                (RvalueRef::<CxxVector<u8>>::bind(__init.as_pointer()),),
            )
        }
    };
}
pub fn nested_emplace_move_5(mut bw: Ptr<Writer>) {
    {
        let __init: Value<Chunk> = Rc::new(RefCell::new(bw.with(|__s| __s.chunk)));
        object!(@guard __init);
        CxxVector::emplace_back(
            (bw.with(|__s| __s.output.clone())).bind_lvalue(),
            (RvalueRef::<Chunk>::bind(__init.as_pointer()),),
        )
    };
}
pub fn self_ref_push_6(mut comps: Ptr<CxxVector<Chunk>>) {
    CxxVector::push_back(
        ((comps).clone()).bind_lvalue(),
        (CxxVector::front(((comps).clone()).bind_lvalue())).bind_lvalue_const(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, i32, i32)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl Pair {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut a: i32) {
        field!(this, first).write(a);
        field!(this, second).write(0);
    }
    pub fn constructor_3(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, first).write(a);
        field!(this, second).write((b * 2));
    }
}
impl Default for Pair {
    fn default() -> Self {
        {
            Pair {
                first: -1_i32,
                second: -1_i32,
            }
        }
    }
}
pub fn emplace_ctor_args_7(mut pairs: Ptr<CxxVector<Pair>>) {
    {
        let __init: Value<Pair> = Rc::new(RefCell::new(<Pair>::default()));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind_lvalue(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
    };
    {
        temporary!(__tmp_3: i32 );
        {
            let __init: Value<Pair> = Rc::new(RefCell::new({
                let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Pair::constructor_2(
                    __v.as_pointer(),
                    (*{
                        temporary!(__tmp_3 = 3);
                        &mut __tmp_3
                    }),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((pairs).clone()).bind_lvalue(),
                (RvalueRef::<Pair>::bind(__init.as_pointer()),),
            )
        }
    };
    {
        temporary!(__tmp_4: i32 );
        temporary!(__tmp_5: i32 );
        {
            let __init: Value<Pair> = Rc::new(RefCell::new({
                let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Pair::constructor_3(
                    __v.as_pointer(),
                    (*{
                        temporary!(__tmp_4 = 4);
                        &mut __tmp_4
                    }),
                    (*{
                        temporary!(__tmp_5 = 5);
                        &mut __tmp_5
                    }),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((pairs).clone()).bind_lvalue(),
                (RvalueRef::<Pair>::bind(__init.as_pointer()),),
            )
        }
    };
}
pub fn emplace_deque_8(mut queue: Ptr<Vec<Pair>>) {
    {
        temporary!(__tmp_6: i32 );
        temporary!(__tmp_7: i32 );
        {
            let mut __tmp_8 = {
                {
                    let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Pair::constructor_3(
                        __v.as_pointer(),
                        (*{
                            temporary!(__tmp_6 = 6);
                            &mut __tmp_6
                        }),
                        (*{
                            temporary!(__tmp_7 = 7);
                            &mut __tmp_7
                        }),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            queue.with_mut(|__v: &mut Vec<Pair>| __v.push(__tmp_8));
        }
    };
    {
        queue.with_mut(|__v: &mut Vec<Pair>| __v.push(<Pair>::default()));
    };
}
pub fn emplace_scalar_9(mut values: Ptr<CxxVector<i64>>, x: i32) {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    {
        let __init: Value<i64> = Rc::new(RefCell::new(0_i64));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((values).clone()).bind_lvalue(),
            (RvalueRef::<i64>::bind(__init.as_pointer()),),
        )
    };
    ({
        {
            let __init: Value<i64> = Rc::new(RefCell::new(((*x.borrow()) as i64)));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((values).clone()).bind_lvalue(),
                (RvalueRef::<i64>::bind(__init.as_pointer()),),
            )
        }
    });
}
pub fn emplace_ref_through_ptr_10(mut pairs: Ptr<CxxVector<Pair>>) {
    let p: Ptr<Pair> = {
        temporary!(__tmp_9: i32 );
        temporary!(__tmp_10: i32 );
        {
            let __init: Value<Pair> = Rc::new(RefCell::new({
                let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Pair::constructor_3(
                    __v.as_pointer(),
                    (*{
                        temporary!(__tmp_9 = 1);
                        &mut __tmp_9
                    }),
                    (*{
                        temporary!(__tmp_10 = 2);
                        &mut __tmp_10
                    }),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((pairs).clone()).bind_lvalue(),
                (RvalueRef::<Pair>::bind(__init.as_pointer()),),
            )
        }
    };
    field!(p, second).write(3);
    {
        temporary!(__tmp_11: i32 );
        {
            field!(
                {
                    let __init: Value<Pair> = Rc::new(RefCell::new({
                        let __v: Value<Pair> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        Pair::constructor_2(
                            __v.as_pointer(),
                            (*{
                                temporary!(__tmp_11 = 4);
                                &mut __tmp_11
                            }),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }));
                    object!(@guard __init);
                    CxxVector::emplace_back(
                        ((pairs).clone()).bind_lvalue(),
                        (RvalueRef::<Pair>::bind(__init.as_pointer()),),
                    )
                },
                second
            )
            .with_mut(|__v| *__v = *__v + 1)
        }
    };
}
pub fn emplace_addr_11(values: Ptr<CxxVector<i32>>) -> Ptr<i32> {
    return {
        temporary!(__tmp_12: i32 );
        ({
            let __init: Value<i32> = Rc::new(RefCell::new(
                (*{
                    temporary!(__tmp_12 = 9);
                    &mut __tmp_12
                }),
            ));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((values).clone()).bind_lvalue(),
                (RvalueRef::<i32>::bind(__init.as_pointer()),),
            )
        })
    };
}
pub fn emplace_self_reads_12(mut values: Ptr<CxxVector<i64>>, mut pairs: Ptr<CxxVector<Pair>>) {
    {
        temporary!(__tmp_13: usize );
        {
            let __init: Value<i64> = Rc::new(RefCell::new(
                ((*{
                    temporary!(__tmp_13 = CxxVector::size(((values).clone()).bind_lvalue_const()));
                    &mut __tmp_13
                }) as i64),
            ));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((values).clone()).bind_lvalue(),
                (RvalueRef::<i64>::bind(__init.as_pointer()),),
            )
        }
    };
    ({
        {
            let __init: Value<Pair> = Rc::new(RefCell::new(
                (*CxxVector::element(((pairs).clone()).bind_lvalue(), 0_usize)
                    .upgrade()
                    .deref()),
            ));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((pairs).clone()).bind_lvalue(),
                (RvalueRef::<Pair>::bind(__init.as_pointer()),),
            )
        }
    });
    {
        temporary!(__tmp_14: i32 );
        {
            let __init: Value<Pair> = Rc::new(RefCell::new({
                let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Pair::constructor_3(
                    __v.as_pointer(),
                    CxxVector::back(((pairs).clone()).bind_lvalue()).with(|__s| __s.first),
                    (*{
                        temporary!(
                            __tmp_14 =
                                ((CxxVector::size(((pairs).clone()).bind_lvalue_const())) as i32)
                        );
                        &mut __tmp_14
                    }),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((pairs).clone()).bind_lvalue(),
                (RvalueRef::<Pair>::bind(__init.as_pointer()),),
            )
        }
    };
}
pub fn emplace_ref_self_read_13(values: Ptr<CxxVector<i64>>) -> Ptr<i64> {
    return {
        let __init: Value<i64> = Rc::new(RefCell::new(
            (CxxVector::front(((values).clone()).bind_lvalue()).read()),
        ));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((values).clone()).bind_lvalue(),
            (RvalueRef::<i64>::bind(__init.as_pointer()),),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(32)]
pub struct Bytes {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<CxxVector<u8>>,
    #[offset(24)]
    #[byte_size(3)]
    #[array_len(3)]
    pub b: Box<[u8]>,
}
impl Bytes {
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, v)));
        field!(this, b).write((0..3).map(|_| 0_u8).collect::<Box<[u8]>>());
    }
}
pub fn emplace_from_element_14(mut v: Ptr<CxxVector<CxxVector<u8>>>) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(CxxVector::data(
        (CxxVector::element(((v).clone()).bind_lvalue(), 0_usize)).bind_lvalue(),
    )));
    {
        temporary!(__tmp_15: Ptr< u8 > );
        {
            let __init: Value<CxxVector<u8>> = Rc::new(RefCell::new({
                let __v: Value<CxxVector<u8>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    DefaultConstructible::default_constructor((__v.as_pointer()));
                    CxxVector::insert_iterators(
                        (__v.as_pointer()).bind_lvalue(),
                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                        ({ (*p.borrow()).clone() }),
                        (*{
                            temporary!(__tmp_15 = (*p.borrow()).offset((3) as isize));
                            &mut __tmp_15
                        })
                        .clone(),
                        |__dst, __src| {
                            let (__return, (__arg0,)) = (__dst, (__src,));
                            __return.write((__arg0.read()));
                        },
                    );
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((v).clone()).bind_lvalue(),
                (RvalueRef::<CxxVector<u8>>::bind(__init.as_pointer()),),
            )
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Plain {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(2)]
    pub b: Box<[f64]>,
}
pub fn emplace_plain_15(mut v: Ptr<CxxVector<Plain>>) {
    let p: Value<Plain> = Rc::new(RefCell::new(Plain {
        a: 1,
        b: Box::new([2_f64, 3_f64]),
    }));
    ({
        {
            let __init: Value<Plain> = Rc::new(RefCell::new((*p.borrow()).clone()));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((v).clone()).bind_lvalue(),
                (RvalueRef::<Plain>::bind(__init.as_pointer()),),
            )
        }
    });
}
thread_local!(
    pub static all_counted_16: Value<Ptr<CxxVector<Counted>>> = {
        let __static = Rc::new(RefCell::new(Ptr::<CxxVector<Counted>>::null()));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(all_counted_16.with(Value::clone).as_pointer())
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub seen: usize,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, seen).write(CxxVector::size(
            ({ (*all_counted_16.with(Value::clone).borrow()).clone() }).bind_lvalue_const(),
        ));
    }
}
impl Counted {}
pub fn emplace_counted_17(mut v: Ptr<CxxVector<Counted>>) {
    {
        temporary!(__tmp_16: i32 );
        {
            let __init: Value<Counted> = Rc::new(RefCell::new({
                let __v: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Counted::constructor_1(
                    __v.as_pointer(),
                    (*{
                        temporary!(__tmp_16 = 1);
                        &mut __tmp_16
                    }),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((v).clone()).bind_lvalue(),
                (RvalueRef::<Counted>::bind(__init.as_pointer()),),
            )
        }
    };
}
pub fn emplace_from_sibling_18(mut s: Ptr<Bytes>) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(array_field_ptr!(s, b)));
    let mut v: Ptr<CxxVector<CxxVector<u8>>> = (field_ptr!(s, v));
    {
        temporary!(__tmp_17: Ptr< u8 > );
        {
            let __init: Value<CxxVector<u8>> = Rc::new(RefCell::new({
                let __v: Value<CxxVector<u8>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    DefaultConstructible::default_constructor((__v.as_pointer()));
                    CxxVector::insert_iterators(
                        (__v.as_pointer()).bind_lvalue(),
                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                        ({ (*p.borrow()).clone() }),
                        (*{
                            temporary!(__tmp_17 = (*p.borrow()).offset((3) as isize));
                            &mut __tmp_17
                        })
                        .clone(),
                        |__dst, __src| {
                            let (__return, (__arg0,)) = (__dst, (__src,));
                            __return.write((__arg0.read()));
                        },
                    );
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((v).clone()).bind_lvalue(),
                (RvalueRef::<CxxVector<u8>>::bind(__init.as_pointer()),),
            )
        }
    };
}
pub fn push_addresses_19(mut dest: Ptr<CxxVector<Ptr<Chunk>>>, chunks: Ptr<CxxVector<Chunk>>) {
    {
        'loop_: for __begin1 in Iterator::new(
            CxxVector::begin(((chunks).clone()).bind_lvalue()),
            CxxVector::end(((chunks).clone()).bind_lvalue()),
        ) {
            let chunk: Ptr<Chunk> =
                Indirection::indirection(((__begin1).clone()).bind_lvalue_const()).as_pointer();
            {
                temporary!(__tmp_18: Value<Ptr< Chunk > >);
                CxxVector::push_back_rvalue(
                    ((dest).clone()).bind_lvalue(),
                    ({
                        temporary!(__tmp_18 = Rc::new(RefCell::new((chunk).clone())));
                        __tmp_18.as_pointer()
                    })
                    .bind_rvalue(),
                )
            };
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(vecs, CxxVector<CxxVector<u8>>, |vecs| {
        DefaultConstructible::default_constructor((vecs.clone()))
    });
    ({ push_param_0((vecs.as_pointer())) });
    assert!((CxxVector::size((vecs.as_pointer()).bind_lvalue_const()) == 1_usize));
    assert!(CxxVector::empty(
        (CxxVector::element((vecs.as_pointer()).bind_lvalue(), 0_usize)).bind_lvalue_const()
    ));
    object!(jpg, JPEGData::constructor_1());
    ({ push_local_from_field_1((jpg.as_pointer()), true) });
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue_const()) == 1_usize)
    );
    assert!(
        (CxxVector::size(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                0_usize
            ))
            .bind_lvalue_const()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                0_usize
            ))
            .bind_lvalue(),
            0_usize
        )
        .read()) as i32)
            == 1)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                0_usize
            ))
            .bind_lvalue(),
            1_usize
        )
        .read()) as i32)
            == 2)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                0_usize
            ))
            .bind_lvalue(),
            2_usize
        )
        .read()) as i32)
            == 3)
    );
    assert!(CxxVector::empty(
        (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue_const()
    ));
    object!(chunks, CxxVector<Chunk>, |chunks| {
        DefaultConstructible::default_constructor((chunks.clone()))
    });
    ({ shrink_through_ptr_2((chunks.as_pointer())) });
    assert!(CxxVector::empty((chunks.as_pointer()).bind_lvalue_const()));
    let w: Value<Writer> = Rc::new(RefCell::new(<Writer>::default()));
    (*w.borrow_mut()).chunk.data = 42;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_push_move_3((w.as_pointer())) });
    assert!((CxxVector::size((chunks.as_pointer()).bind_lvalue_const()) == 1_usize));
    assert!(
        (CxxVector::element((chunks.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.data)
            == 42)
    );
    ({ emplace_local_from_field_4((jpg.as_pointer()), false) });
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue_const()) == 1_usize)
    );
    assert!(
        (CxxVector::size(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                0_usize
            ))
            .bind_lvalue_const()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                0_usize
            ))
            .bind_lvalue(),
            0_usize
        )
        .read()) as i32)
            == 1)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                0_usize
            ))
            .bind_lvalue(),
            2_usize
        )
        .read()) as i32)
            == 3)
    );
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue_const()) == 1_usize)
    );
    (*w.borrow_mut()).chunk.data = 99;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_emplace_move_5((w.as_pointer())) });
    assert!((CxxVector::size((chunks.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        (CxxVector::element((chunks.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.data)
            == 99)
    );
    ({ self_ref_push_6((chunks.as_pointer())) });
    assert!((CxxVector::size((chunks.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (CxxVector::element((chunks.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.data)
            == 42)
    );
    object!(pairs, CxxVector<Pair>, |pairs| {
        DefaultConstructible::default_constructor((pairs.clone()))
    });
    ({ emplace_ctor_args_7((pairs.as_pointer())) });
    assert!((CxxVector::size((pairs.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (CxxVector::element((pairs.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.first)
            == -1_i32)
            && (CxxVector::element((pairs.as_pointer()).bind_lvalue(), 0_usize)
                .with(|__s| __s.second)
                == -1_i32)
    );
    assert!(
        (CxxVector::element((pairs.as_pointer()).bind_lvalue(), 1_usize).with(|__s| __s.first)
            == 3)
            && (CxxVector::element((pairs.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.second)
                == 0)
    );
    assert!(
        (CxxVector::element((pairs.as_pointer()).bind_lvalue(), 2_usize).with(|__s| __s.first)
            == 4)
            && (CxxVector::element((pairs.as_pointer()).bind_lvalue(), 2_usize)
                .with(|__s| __s.second)
                == 10)
    );
    let queue: Value<Vec<Pair>> = Rc::new(RefCell::new(Vec::new()));
    ({ emplace_deque_8((queue.as_pointer())) });
    assert!(
        (queue.decay().with(|__s| __s.first) == 6) && (queue.decay().with(|__s| __s.second) == 14)
    );
    assert!(
        ({
            ({
                let __n = (*queue.borrow()).len() - 1;
                queue.decay().offset((__n) as isize)
            }
            .with(|__s| __s.first)
                == -1_i32)
                && ({
                    let __n = (*queue.borrow()).len() - 1;
                    queue.decay().offset((__n) as isize)
                }
                .with(|__s| __s.second)
                    == -1_i32)
        })
    );
    object!(values, CxxVector<i64>, |values| {
        DefaultConstructible::default_constructor((values.clone()))
    });
    ({ emplace_scalar_9((values.as_pointer()), 7) });
    assert!((CxxVector::size((values.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), 0_usize).read()) == 0_i64));
    assert!(((CxxVector::element((values.as_pointer()).bind_lvalue(), 1_usize).read()) == 7_i64));
    object!(ints, CxxVector<i32>, |ints| {
        DefaultConstructible::default_constructor((ints.clone()))
    });
    {
        temporary!(__tmp_19: i32 );
        {
            let __init: Value<i32> = Rc::new(RefCell::new(
                (*{
                    temporary!(__tmp_19 = 0);
                    &mut __tmp_19
                }),
            ));
            object!(@guard __init);
            CxxVector::emplace_back(
                (ints.as_pointer()).bind_lvalue(),
                (RvalueRef::<i32>::bind(__init.as_pointer()),),
            )
        }
    };
    let r: Ptr<i32> = {
        temporary!(__tmp_20: i32 );
        {
            let __init: Value<i32> = Rc::new(RefCell::new(
                (*{
                    temporary!(__tmp_20 = 1);
                    &mut __tmp_20
                }),
            ));
            object!(@guard __init);
            CxxVector::emplace_back(
                (ints.as_pointer()).bind_lvalue(),
                (RvalueRef::<i32>::bind(__init.as_pointer()),),
            )
        }
    };
    r.write(5);
    let mut q: Ptr<i32> = ({ emplace_addr_11(ints.as_pointer()) });
    {
        q.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((CxxVector::size((ints.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((ints.as_pointer()).bind_lvalue(), 1_usize).read()) == 5))
            && ((CxxVector::element((ints.as_pointer()).bind_lvalue(), 2_usize).read()) == 10)
    );
    let ints_queue: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    {
        temporary!(__tmp_21: i32 );
        {
            {
                (*ints_queue.borrow_mut()).push(
                    (*{
                        temporary!(__tmp_21 = 2);
                        &mut __tmp_21
                    }),
                );
                let __n = (*ints_queue.borrow()).len() - 1;
                ints_queue.decay().offset((__n) as isize)
            }
            .with_mut(|__v| *__v = *__v + 3)
        }
    };
    assert!(((ints_queue.decay().read()) == 5));
    object!(more_pairs, CxxVector<Pair>, |more_pairs| {
        DefaultConstructible::default_constructor((more_pairs.clone()))
    });
    ({ emplace_ref_through_ptr_10((more_pairs.as_pointer())) });
    assert!(
        (CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), 0_usize)
            .with(|__s| __s.first)
            == 1)
            && (CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), 0_usize)
                .with(|__s| __s.second)
                == 3)
    );
    assert!(
        (CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), 1_usize)
            .with(|__s| __s.first)
            == 4)
            && (CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.second)
                == 1)
    );
    object!(self_values, CxxVector<i64>, |self_values| {
        temporary!(__tmp_23: Value<Box<[ i64 ]> > );
        temporary!(__tmp_22: Value<CxxInitializerList<i64> >);
        Constructor::constructor(
            (self_values.clone()),
            (({
                temporary!(
                    __tmp_22 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_23 = Rc::new(RefCell::new(Box::new([7_i64,]))));
                            __tmp_23.decay()
                        },
                        1
                    )))
                );
                __tmp_22.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    object!(self_pairs, CxxVector<Pair>, |self_pairs| {
        DefaultConstructible::default_constructor((self_pairs.clone()))
    });
    {
        temporary!(__tmp_24: i32 );
        temporary!(__tmp_25: i32 );
        {
            let __init: Value<Pair> = Rc::new(RefCell::new({
                let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Pair::constructor_3(
                    __v.as_pointer(),
                    (*{
                        temporary!(__tmp_24 = 1);
                        &mut __tmp_24
                    }),
                    (*{
                        temporary!(__tmp_25 = 2);
                        &mut __tmp_25
                    }),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            object!(@guard __init);
            CxxVector::emplace_back(
                (self_pairs.as_pointer()).bind_lvalue(),
                (RvalueRef::<Pair>::bind(__init.as_pointer()),),
            )
        }
    };
    ({ emplace_self_reads_12((self_values.as_pointer()), (self_pairs.as_pointer())) });
    {
        ({ emplace_ref_self_read_13(self_values.as_pointer()) }).with_mut(|__v| *__v = *__v + 1_i64)
    };
    assert!(
        ((CxxVector::size((self_values.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((self_values.as_pointer()).bind_lvalue(), 1_usize).read())
                == 1_i64))
            && ((CxxVector::element((self_values.as_pointer()).bind_lvalue(), 2_usize).read())
                == 8_i64)
    );
    assert!(
        (CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), 1_usize)
            .with(|__s| __s.first)
            == 1)
            && (CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.second)
                == 4)
    );
    assert!(
        (CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), 2_usize)
            .with(|__s| __s.first)
            == 1)
            && (CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), 2_usize)
                .with(|__s| __s.second)
                == 4)
    );
    object!(rows, CxxVector<CxxVector<u8>>, |rows| {
        temporary!(__tmp_29: Value<Box<[ u8 ]> > );
        temporary!(__tmp_28: Value<CxxInitializerList<u8> >);
        temporary!(__tmp_27: Value<Box<[ CxxVector<u8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_26: Value<CxxInitializerList<CxxVector<u8>> >);
        Constructor::constructor(
            (rows.clone()),
            (({
                temporary!(
                    __tmp_26 = Rc::new(RefCell::new(CxxInitializerList::new(
                        {
                            temporary!(__tmp_27, {
                                Constructor::constructor(
                                    (__tmp_27.as_pointer().decay().offset(0)),
                                    (({
                                        temporary!(
                                            __tmp_28 =
                                                Rc::new(RefCell::new(CxxInitializerList::new(
                                                    {
                                                        temporary!(
                                                            __tmp_29 =
                                                                Rc::new(RefCell::new(Box::new([
                                                                    1_u8, 2_u8, 3_u8,
                                                                ])))
                                                        );
                                                        __tmp_29.decay()
                                                    },
                                                    3
                                                )))
                                        );
                                        __tmp_28.as_pointer()
                                    })
                                    .bind_parameter_object(),),
                                );
                            });
                            __tmp_27.decay()
                        },
                        1
                    )))
                );
                __tmp_26.as_pointer()
            })
            .bind_parameter_object(),),
        )
    });
    ({ emplace_from_element_14((rows.as_pointer())) });
    assert!(
        (CxxVector::size((rows.as_pointer()).bind_lvalue_const()) == 2_usize)
            && (((CxxVector::element(
                (CxxVector::element((rows.as_pointer()).bind_lvalue(), 1_usize)).bind_lvalue(),
                2_usize
            )
            .read()) as i32)
                == 3)
    );
    object!(bytes, Bytes, |bytes| {
        DefaultConstructible::default_constructor((field_ptr!(bytes.clone(), v)));
        (field_ptr!(bytes.clone(), b)).write(Box::new([4_u8, 5_u8, 6_u8]));
    });
    ({ emplace_from_sibling_18((bytes.as_pointer())) });
    assert!(
        (CxxVector::size((field_ptr!(bytes.as_pointer(), v)).bind_lvalue_const()) == 1_usize)
            && (((CxxVector::element(
                (CxxVector::element((field_ptr!(bytes.as_pointer(), v)).bind_lvalue(), 0_usize))
                    .bind_lvalue(),
                2_usize
            )
            .read()) as i32)
                == 6)
    );
    object!(plains, CxxVector<Plain>, |plains| {
        DefaultConstructible::default_constructor((plains.clone()))
    });
    ({ emplace_plain_15((plains.as_pointer())) });
    assert!(
        (CxxVector::element((plains.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.a) == 1)
            && ((array_elem!(
                CxxVector::element((plains.as_pointer()).bind_lvalue(), 0_usize),
                b,
                1
            )
            .read())
                == 3_f64)
    );
    object!(counted, CxxVector<Counted>, |counted| {
        DefaultConstructible::default_constructor((counted.clone()))
    });
    all_counted_16.with(|rc| *rc.borrow_mut() = (counted.as_pointer()));
    ({ emplace_counted_17((counted.as_pointer())) });
    ({ emplace_counted_17((counted.as_pointer())) });
    assert!(
        (CxxVector::element((counted.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.seen)
            == 0_usize)
            && (CxxVector::element((counted.as_pointer()).bind_lvalue(), 1_usize)
                .with(|__s| __s.seen)
                == 1_usize)
    );
    object!(pointers, CxxVector<Ptr<Chunk>>, |pointers| {
        DefaultConstructible::default_constructor((pointers.clone()))
    });
    ({ push_addresses_19((pointers.as_pointer()), chunks.as_pointer()) });
    assert!(
        ((CxxVector::size((pointers.as_pointer()).bind_lvalue_const()) == 3_usize)
            && ((CxxVector::element((pointers.as_pointer()).bind_lvalue(), 0_usize).read())
                == (CxxVector::element((chunks.as_pointer()).bind_lvalue(), 0_usize))))
            && ((CxxVector::element((pointers.as_pointer()).bind_lvalue(), 2_usize).read())
                == (CxxVector::element((chunks.as_pointer()).bind_lvalue(), 2_usize)))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = all_counted_16.with(|_| ());
}

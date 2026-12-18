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
            (temporary!(
                __tmp_0,
                DefaultConstructible::default_constructor((__tmp_0.as_pointer()))
            ))
            .bind_rvalue(),
        )
    };
}
pub fn push_local_from_field_1(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<CxxVector<CxxVector<u8>>> = Ptr::<CxxVector<CxxVector<u8>>>::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    {
        temporary!(__tmp_2: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back_rvalue(
            ((dest).clone()).bind_lvalue(),
            (temporary!(__tmp_1, {
                DefaultConstructible::default_constructor((__tmp_1.as_pointer()));
                let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(CxxVector::end(
                    (__tmp_1.as_pointer()).bind_lvalue(),
                )));
                CxxVector::insert_iterators(
                    (__tmp_1.as_pointer()).bind_lvalue(),
                    ParameterObject::bind(__pos.as_pointer()),
                    (temporary!(__tmp_2 = Rc::new(RefCell::new(head.decay()))))
                        .bind_parameter_object(),
                    (temporary!(
                        __tmp_3 = Rc::new(RefCell::new(head.decay().offset((3) as isize)))
                    ))
                    .bind_parameter_object(),
                    |__dst, __src| {
                        let (__return, (__arg0,)) = (__dst, (__src,));
                        let __arg0 = __arg0.as_pointer();
                        __return.write((__arg0.read()));
                    },
                );
            }))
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
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<CxxVector<CxxVector<u8>>> = Ptr::<CxxVector<CxxVector<u8>>>::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    {
        temporary!(__tmp_4: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __init: Value<CxxVector<u8>> = Rc::new(RefCell::new({
                let __v: Value<CxxVector<u8>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    DefaultConstructible::default_constructor((__v.as_pointer()));
                    let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                    ));
                    CxxVector::insert_iterators(
                        (__v.as_pointer()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(__tmp_4 = Rc::new(RefCell::new(head.decay()))))
                            .bind_parameter_object(),
                        (temporary!(
                            __tmp_5 = Rc::new(RefCell::new(head.decay().offset((3) as isize)))
                        ))
                        .bind_parameter_object(),
                        |__dst, __src| {
                            let (__return, (__arg0,)) = (__dst, (__src,));
                            let __arg0 = __arg0.as_pointer();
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
            .bind_lvalue()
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
        .bind_lvalue()
    };
}
pub fn self_ref_push_6(mut comps: Ptr<CxxVector<Chunk>>) {
    CxxVector::push_back(
        ((comps).clone()).bind_lvalue(),
        ((CxxVector::front(((comps).clone()).bind_lvalue()).bind_lvalue()).as_pointer())
            .bind_lvalue_const(),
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
        .bind_lvalue()
    };
    {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_2(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind_lvalue(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    };
    {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(__v.as_pointer(), 4, 5);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind_lvalue(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    };
}
pub fn emplace_deque_8(mut queue: Ptr<Vec<Pair>>) {
    {
        let __init: Pair = {
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(__v.as_pointer(), 6, 7);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
        (queue).with_mut(|__v| __v.push(__init));
        let __n = (queue).with(|__v| __v.len()) - 1;
        (queue).decay().offset(__n).bind_lvalue()
    };
    {
        let __init: Pair = <Pair>::default();
        (queue).with_mut(|__v| __v.push(__init));
        let __n = (queue).with(|__v| __v.len()) - 1;
        (queue).decay().offset(__n).bind_lvalue()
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
        .bind_lvalue()
    };
    ({
        {
            let __init: Value<i64> = Rc::new(RefCell::new(((*x.borrow()) as i64)));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((values).clone()).bind_lvalue(),
                (RvalueRef::<i64>::bind(__init.as_pointer()),),
            )
            .bind_lvalue()
        }
    });
}
pub fn emplace_ref_through_ptr_10(mut pairs: Ptr<CxxVector<Pair>>) {
    let p: Ptr<Pair> = ({
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(__v.as_pointer(), 1, 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind_lvalue(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    })
    .as_pointer();
    field!(p, second).write(3);
    {
        field!(
            ({
                let __init: Value<Pair> = Rc::new(RefCell::new({
                    let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Pair::constructor_2(__v.as_pointer(), 4);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
                object!(@guard __init);
                CxxVector::emplace_back(
                    ((pairs).clone()).bind_lvalue(),
                    (RvalueRef::<Pair>::bind(__init.as_pointer()),),
                )
                .bind_lvalue()
            })
            .as_pointer(),
            second
        )
        .with_mut(|__v| *__v = *__v + 1)
    };
}
pub fn emplace_addr_11(values: LvalueRef<CxxVector<i32>>) -> Ptr<i32> {
    let values = values.as_pointer();
    return (({
        let __init: Value<i32> = Rc::new(RefCell::new(9));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((values).clone()).bind_lvalue(),
            (RvalueRef::<i32>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    })
    .as_pointer());
}
pub fn emplace_self_reads_12(mut values: Ptr<CxxVector<i64>>, mut pairs: Ptr<CxxVector<Pair>>) {
    {
        let __init: Value<i64> = Rc::new(RefCell::new(
            ((CxxVector::size(((values).clone()).bind_lvalue_const())) as i64),
        ));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((values).clone()).bind_lvalue(),
            (RvalueRef::<i64>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    };
    ({
        {
            let __init: Value<Pair> = Rc::new(RefCell::new(
                (*(CxxVector::element(((pairs).clone()).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_pointer()
                    .upgrade()
                    .deref()),
            ));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((pairs).clone()).bind_lvalue(),
                (RvalueRef::<Pair>::bind(__init.as_pointer()),),
            )
            .bind_lvalue()
        }
    });
    {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(
                __v.as_pointer(),
                (CxxVector::back(((pairs).clone()).bind_lvalue()).bind_lvalue())
                    .as_pointer()
                    .with(|__s| __s.first),
                ((CxxVector::size(((pairs).clone()).bind_lvalue_const())) as i32),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind_lvalue(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    };
}
pub fn emplace_ref_self_read_13(values: LvalueRef<CxxVector<i64>>) -> LvalueRef<i64> {
    let values = values.as_pointer();
    return LvalueRef::bind(
        ({
            let __init: Value<i64> = Rc::new(RefCell::new(
                ((CxxVector::front(((values).clone()).bind_lvalue()).bind_lvalue())
                    .as_pointer()
                    .read()),
            ));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((values).clone()).bind_lvalue(),
                (RvalueRef::<i64>::bind(__init.as_pointer()),),
            )
            .bind_lvalue()
        })
        .as_pointer(),
    );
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
        ((CxxVector::element(((v).clone()).bind_lvalue(), (0_usize)).bind_lvalue()).as_pointer())
            .bind_lvalue(),
    )));
    {
        temporary!(__tmp_6: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __init: Value<CxxVector<u8>> = Rc::new(RefCell::new({
                let __v: Value<CxxVector<u8>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    DefaultConstructible::default_constructor((__v.as_pointer()));
                    let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                    ));
                    CxxVector::insert_iterators(
                        (__v.as_pointer()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(__tmp_6 = Rc::new(RefCell::new((*p.borrow()).clone()))))
                            .bind_parameter_object(),
                        (temporary!(
                            __tmp_7 = Rc::new(RefCell::new((*p.borrow()).offset((3) as isize)))
                        ))
                        .bind_parameter_object(),
                        |__dst, __src| {
                            let (__return, (__arg0,)) = (__dst, (__src,));
                            let __arg0 = __arg0.as_pointer();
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
            .bind_lvalue()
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
        b: Box::<[_]>::from([2_f64, 3_f64]),
    }));
    ({
        {
            let __init: Value<Plain> = Rc::new(RefCell::new((*p.borrow()).clone()));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((v).clone()).bind_lvalue(),
                (RvalueRef::<Plain>::bind(__init.as_pointer()),),
            )
            .bind_lvalue()
        }
    });
}
thread_local!(
    pub static all_counted_16: Value<Ptr<CxxVector<Counted>>> =
        Rc::new(RefCell::new(Ptr::<CxxVector<Counted>>::null()));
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
        let __init: Value<Counted> = Rc::new(RefCell::new({
            let __v: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Counted::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((v).clone()).bind_lvalue(),
            (RvalueRef::<Counted>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    };
}
pub fn emplace_from_sibling_18(mut s: Ptr<Bytes>) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(array_field_ptr!(s, b)));
    let mut v: Ptr<CxxVector<CxxVector<u8>>> = (field_ptr!(s, v));
    {
        temporary!(__tmp_8: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __init: Value<CxxVector<u8>> = Rc::new(RefCell::new({
                let __v: Value<CxxVector<u8>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    DefaultConstructible::default_constructor((__v.as_pointer()));
                    let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                        CxxVector::end((__v.as_pointer()).bind_lvalue()),
                    ));
                    CxxVector::insert_iterators(
                        (__v.as_pointer()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(__tmp_8 = Rc::new(RefCell::new((*p.borrow()).clone()))))
                            .bind_parameter_object(),
                        (temporary!(
                            __tmp_9 = Rc::new(RefCell::new((*p.borrow()).offset((3) as isize)))
                        ))
                        .bind_parameter_object(),
                        |__dst, __src| {
                            let (__return, (__arg0,)) = (__dst, (__src,));
                            let __arg0 = __arg0.as_pointer();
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
            .bind_lvalue()
        }
    };
}
pub fn push_addresses_19(
    mut dest: Ptr<CxxVector<Ptr<Chunk>>>,
    chunks: LvalueRef<CxxVector<Chunk>>,
) {
    let chunks = chunks.as_pointer();
    {
        object!(__begin1, (RandomAccessIterator<Chunk>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(((chunks).clone()).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<Chunk>), |__end1| (__end1
            .clone())
        .write(CxxVector::end(((chunks).clone()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let chunk: Ptr<Chunk> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            CxxVector::push_back_rvalue(
                ((dest).clone()).bind_lvalue(),
                ((Rc::new(RefCell::new((chunk).clone()))).as_pointer()).bind_rvalue(),
            );
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(vecs, (CxxVector<CxxVector<u8>>), |vecs| {
        DefaultConstructible::default_constructor((vecs.clone()))
    });
    ({ push_param_0((vecs.as_pointer())) });
    assert!((CxxVector::size((vecs.as_pointer()).bind_lvalue_const()) == 1_usize));
    assert!(
        (CxxVector::empty(
            ((CxxVector::element((vecs.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer())
            .bind_lvalue_const()
        ))
    );
    object!(jpg, JPEGData::constructor_1());
    ({ push_local_from_field_1((jpg.as_pointer()), true) });
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue_const()) == 1_usize)
    );
    assert!(
        (CxxVector::size(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 3_usize)
    );
    assert!(
        ((((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (0_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read()) as i32)
            == 1)
    );
    assert!(
        ((((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (1_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read()) as i32)
            == 2)
    );
    assert!(
        ((((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (2_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read()) as i32)
            == 3)
    );
    assert!((CxxVector::empty((field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue_const())));
    object!(chunks, (CxxVector<Chunk>), |chunks| {
        DefaultConstructible::default_constructor((chunks.clone()))
    });
    ({ shrink_through_ptr_2((chunks.as_pointer())) });
    assert!((CxxVector::empty((chunks.as_pointer()).bind_lvalue_const())));
    let w: Value<Writer> = Rc::new(RefCell::new(<Writer>::default()));
    (*w.borrow_mut()).chunk.data = 42;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_push_move_3((w.as_pointer())) });
    assert!((CxxVector::size((chunks.as_pointer()).bind_lvalue_const()) == 1_usize));
    assert!(
        ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.data)
            == 42)
    );
    ({ emplace_local_from_field_4((jpg.as_pointer()), false) });
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue_const()) == 1_usize)
    );
    assert!(
        (CxxVector::size(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue_const()
        ) == 3_usize)
    );
    assert!(
        ((((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (0_usize)
        )
        .bind_lvalue())
        .as_pointer()
        .read()) as i32)
            == 1)
    );
    assert!(
        ((((CxxVector::element(
            ((CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind_lvalue(),
                (0_usize)
            )
            .bind_lvalue())
            .as_pointer())
            .bind_lvalue(),
            (2_usize)
        )
        .bind_lvalue())
        .as_pointer()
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
        ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.data)
            == 99)
    );
    ({ self_ref_push_6((chunks.as_pointer())) });
    assert!((CxxVector::size((chunks.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.data)
            == 42)
    );
    object!(pairs, (CxxVector<Pair>), |pairs| {
        DefaultConstructible::default_constructor((pairs.clone()))
    });
    ({ emplace_ctor_args_7((pairs.as_pointer())) });
    assert!((CxxVector::size((pairs.as_pointer()).bind_lvalue_const()) == 3_usize));
    assert!(
        (((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.first)
            == -1_i32)
            && ((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.second)
                == -1_i32))
    );
    assert!(
        (((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.first)
            == 3)
            && ((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.second)
                == 0))
    );
    assert!(
        (((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.first)
            == 4)
            && ((CxxVector::element((pairs.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
                .as_pointer()
                .with(|__s| __s.second)
                == 10))
    );
    let queue: Value<Vec<Pair>> = Rc::new(RefCell::new(Vec::new()));
    let _dtor_queue = std::mem::DropGuard::new(queue.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    ({ emplace_deque_8((queue.as_pointer())) });
    assert!(
        ((((queue.as_pointer()).decay().bind_lvalue())
            .as_pointer()
            .with(|__s| __s.first)
            == 6)
            && (((queue.as_pointer()).decay().bind_lvalue())
                .as_pointer()
                .with(|__s| __s.second)
                == 14))
    );
    assert!(
        ((({
            let __n = (queue.as_pointer()).with(|__v| __v.len()) - 1;
            (queue.as_pointer()).decay().offset(__n).bind_lvalue()
        })
        .as_pointer()
        .with(|__s| __s.first)
            == -1_i32)
            && (({
                let __n = (queue.as_pointer()).with(|__v| __v.len()) - 1;
                (queue.as_pointer()).decay().offset(__n).bind_lvalue()
            })
            .as_pointer()
            .with(|__s| __s.second)
                == -1_i32))
    );
    object!(values, (CxxVector<i64>), |values| {
        DefaultConstructible::default_constructor((values.clone()))
    });
    ({ emplace_scalar_9((values.as_pointer()), 7) });
    assert!((CxxVector::size((values.as_pointer()).bind_lvalue_const()) == 2_usize));
    assert!(
        (((CxxVector::element((values.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 0_i64)
    );
    assert!(
        (((CxxVector::element((values.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .read())
            == 7_i64)
    );
    object!(ints, (CxxVector<i32>), |ints| {
        DefaultConstructible::default_constructor((ints.clone()))
    });
    {
        let __init: Value<i32> = Rc::new(RefCell::new(0));
        object!(@guard __init);
        CxxVector::emplace_back(
            (ints.as_pointer()).bind_lvalue(),
            (RvalueRef::<i32>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    };
    let r: Ptr<i32> = ({
        let __init: Value<i32> = Rc::new(RefCell::new(1));
        object!(@guard __init);
        CxxVector::emplace_back(
            (ints.as_pointer()).bind_lvalue(),
            (RvalueRef::<i32>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    })
    .as_pointer();
    r.write(5);
    let mut q: Ptr<i32> = ({ emplace_addr_11(LvalueRef::bind(ints.as_pointer())) });
    {
        q.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        (((CxxVector::size((ints.as_pointer()).bind_lvalue_const()) == 3_usize)
            && (((CxxVector::element((ints.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 5))
            && (((CxxVector::element((ints.as_pointer()).bind_lvalue(), (2_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 10))
    );
    let ints_queue: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    let _dtor_ints_queue = std::mem::DropGuard::new(ints_queue.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        ({
            let __init: i32 = 2;
            (ints_queue.as_pointer()).with_mut(|__v| __v.push(__init));
            let __n = (ints_queue.as_pointer()).with(|__v| __v.len()) - 1;
            (ints_queue.as_pointer()).decay().offset(__n).bind_lvalue()
        })
        .as_pointer()
        .with_mut(|__v| *__v = *__v + 3)
    };
    assert!(
        ((((ints_queue.as_pointer()).decay().bind_lvalue())
            .as_pointer()
            .read())
            == 5)
    );
    object!(more_pairs, (CxxVector<Pair>), |more_pairs| {
        DefaultConstructible::default_constructor((more_pairs.clone()))
    });
    ({ emplace_ref_through_ptr_10((more_pairs.as_pointer())) });
    assert!(
        (((CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.first)
            == 1)
            && ((CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), (0_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.second)
                == 3))
    );
    assert!(
        (((CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.first)
            == 4)
            && ((CxxVector::element((more_pairs.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.second)
                == 1))
    );
    object!(self_values, (CxxVector<i64>), |self_values| {
        Constructor::constructor(
            (self_values.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([7_i64])))).decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(self_pairs, (CxxVector<Pair>), |self_pairs| {
        DefaultConstructible::default_constructor((self_pairs.clone()))
    });
    {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(__v.as_pointer(), 1, 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (self_pairs.as_pointer()).bind_lvalue(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
        .bind_lvalue()
    };
    ({ emplace_self_reads_12((self_values.as_pointer()), (self_pairs.as_pointer())) });
    {
        ({ emplace_ref_self_read_13(LvalueRef::bind(self_values.as_pointer())) })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1_i64)
    };
    assert!(
        (((CxxVector::size((self_values.as_pointer()).bind_lvalue_const()) == 3_usize)
            && (((CxxVector::element((self_values.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 1_i64))
            && (((CxxVector::element((self_values.as_pointer()).bind_lvalue(), (2_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == 8_i64))
    );
    assert!(
        (((CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.first)
            == 1)
            && ((CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.second)
                == 4))
    );
    assert!(
        (((CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), (2_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.first)
            == 1)
            && ((CxxVector::element((self_pairs.as_pointer()).bind_lvalue(), (2_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.second)
                == 4))
    );
    object!(rows, (CxxVector<CxxVector<u8>>), |rows| {
        temporary!(__tmp_10: Value<Box<[ CxxVector<u8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        Constructor::constructor(
            (rows.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_10, {
                    Constructor::constructor(
                        (__tmp_10.as_pointer().decay().offset(0)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8])))).decay()),
                            3,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                })
                .decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    ({ emplace_from_element_14((rows.as_pointer())) });
    assert!(
        ((CxxVector::size((rows.as_pointer()).bind_lvalue_const()) == 2_usize)
            && ((((CxxVector::element(
                ((CxxVector::element((rows.as_pointer()).bind_lvalue(), (1_usize)).bind_lvalue())
                    .as_pointer())
                .bind_lvalue(),
                (2_usize)
            )
            .bind_lvalue())
            .as_pointer()
            .read()) as i32)
                == 3))
    );
    object!(bytes, (Bytes), |bytes| {
        DefaultConstructible::default_constructor((field_ptr!(bytes.clone(), v)));
        (field_ptr!(bytes.clone(), b)).write(Box::<[_]>::from([4_u8, 5_u8, 6_u8]));
    });
    ({ emplace_from_sibling_18((bytes.as_pointer())) });
    assert!(
        ((CxxVector::size((field_ptr!(bytes.as_pointer(), v)).bind_lvalue_const()) == 1_usize)
            && ((((CxxVector::element(
                ((CxxVector::element(
                    (field_ptr!(bytes.as_pointer(), v)).bind_lvalue(),
                    (0_usize)
                )
                .bind_lvalue())
                .as_pointer())
                .bind_lvalue(),
                (2_usize)
            )
            .bind_lvalue())
            .as_pointer()
            .read()) as i32)
                == 6))
    );
    object!(plains, (CxxVector<Plain>), |plains| {
        DefaultConstructible::default_constructor((plains.clone()))
    });
    ({ emplace_plain_15((plains.as_pointer())) });
    assert!(
        (((CxxVector::element((plains.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.a)
            == 1)
            && ((array_elem!(
                (CxxVector::element((plains.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
                    .as_pointer(),
                b,
                1
            )
            .read())
                == 3_f64))
    );
    object!(counted, (CxxVector<Counted>), |counted| {
        DefaultConstructible::default_constructor((counted.clone()))
    });
    all_counted_16.with(|rc| *rc.borrow_mut() = (counted.as_pointer()));
    ({ emplace_counted_17((counted.as_pointer())) });
    ({ emplace_counted_17((counted.as_pointer())) });
    assert!(
        (((CxxVector::element((counted.as_pointer()).bind_lvalue(), (0_usize)).bind_lvalue())
            .as_pointer()
            .with(|__s| __s.seen)
            == 0_usize)
            && ((CxxVector::element((counted.as_pointer()).bind_lvalue(), (1_usize))
                .bind_lvalue())
            .as_pointer()
            .with(|__s| __s.seen)
                == 1_usize))
    );
    object!(pointers, (CxxVector<Ptr<Chunk>>), |pointers| {
        DefaultConstructible::default_constructor((pointers.clone()))
    });
    ({
        push_addresses_19(
            (pointers.as_pointer()),
            LvalueRef::bind(chunks.as_pointer()),
        )
    });
    assert!(
        (((CxxVector::size((pointers.as_pointer()).bind_lvalue_const()) == 3_usize)
            && (((CxxVector::element((pointers.as_pointer()).bind_lvalue(), (0_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (0_usize))
                    .bind_lvalue())
                .as_pointer())))
            && (((CxxVector::element((pointers.as_pointer()).bind_lvalue(), (2_usize))
                .bind_lvalue())
            .as_pointer()
            .read())
                == ((CxxVector::element((chunks.as_pointer()).bind_lvalue(), (2_usize))
                    .bind_lvalue())
                .as_pointer())))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = all_counted_16.with(|_| ());
}

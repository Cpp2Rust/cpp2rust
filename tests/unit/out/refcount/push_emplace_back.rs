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
#[byte_size(4)]
pub struct Chunk {
    #[offset(0)]
    pub data: i32,
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(16)]
pub struct Writer {
    #[offset(0)]
    #[byte_size(8)]
    pub output: Ptr<CxxVector<Chunk, CxxStdAllocator<Chunk>>>,
    #[offset(8)]
    #[byte_size(4)]
    pub chunk: Chunk,
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(48)]
pub struct JPEGData {
    #[offset(0)]
    #[byte_size(24)]
    pub com_data: CxxVector<
        CxxVector<u8, CxxStdAllocator<u8>>,
        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
    >,
    #[offset(24)]
    #[byte_size(24)]
    pub app_data: CxxVector<
        CxxVector<u8, CxxStdAllocator<u8>>,
        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
    >,
}
impl JPEGData {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for JPEGData {
    fn default() -> Self {
        {
            JPEGData {
                com_data: {
                    object!(
                        __v,
                        CxxVector<
                            CxxVector<u8, CxxStdAllocator<u8>>,
                            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                        >
                    );
                    move_constructed(&__v.as_pointer())
                },
                app_data: {
                    object!(
                        __v,
                        CxxVector<
                            CxxVector<u8, CxxStdAllocator<u8>>,
                            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                        >
                    );
                    move_constructed(&__v.as_pointer())
                },
            }
        }
    }
}
pub fn push_param_0(
    mut dest: Ptr<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    >,
) {
    match (Rc::new(RefCell::new({
        object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >);
        move_constructed(&__v.as_pointer())
    }))
    .as_pointer(),)
    {
        (__tmp_0,) => CxxVector::push_back_rvalue(
            ((dest).clone()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >>(),
            ((__tmp_0).clone()).bind::<RvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
        ),
    };
}
pub fn push_local_from_field_1(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    > = Ptr::<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    >::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    match (Rc::new(RefCell::new({
        object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >);
        CxxVector::insert_iterators(
            LvalueRef::bind(__v.as_pointer()),
            CxxVector::end(LvalueRef::bind(__v.as_pointer())),
            head.decay(),
            head.decay().offset((3) as isize),
        );
        move_constructed(&__v.as_pointer())
    }))
    .as_pointer(),)
    {
        (__tmp_1,) => CxxVector::push_back_rvalue(
            ((dest).clone()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >>(),
            ((__tmp_1).clone()).bind::<RvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
        ),
    };
}
pub fn shrink_through_ptr_2(mut comps: Ptr<CxxVector<Chunk, CxxStdAllocator<Chunk>>>) {
    CxxVector::shrink_to_fit(
        ((comps).clone()).bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
    );
}
pub fn nested_push_move_3(mut bw: Ptr<Writer>) {
    CxxVector::push_back_rvalue(
        (bw.with(|__s| __s.output.clone()))
            .bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
        (field_ptr!(bw, chunk)).bind::<RvalueRef<Chunk>>(),
    );
}
pub fn emplace_local_from_field_4(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    > = Ptr::<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    >::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    {
        let __init: Value<CxxVector<u8, CxxStdAllocator<u8>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >);
            CxxVector::insert_iterators(
                LvalueRef::bind(__v.as_pointer()),
                CxxVector::end(LvalueRef::bind(__v.as_pointer())),
                head.decay(),
                head.decay().offset((3) as isize),
            );
            move_constructed(&__v.as_pointer())
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((dest).clone()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >>(),
            (RvalueRef::<CxxVector<u8, CxxStdAllocator<u8>>>::bind(
                __init.as_pointer(),
            ),),
        )
    };
}
pub fn nested_emplace_move_5(mut bw: Ptr<Writer>) {
    {
        let __init: Value<Chunk> = Rc::new(RefCell::new(bw.with(|__s| __s.chunk)));
        object!(@guard __init);
        CxxVector::emplace_back(
            (bw.with(|__s| __s.output.clone()))
                .bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
            (RvalueRef::<Chunk>::bind(__init.as_pointer()),),
        )
    };
}
pub fn self_ref_push_6(mut comps: Ptr<CxxVector<Chunk, CxxStdAllocator<Chunk>>>) {
    CxxVector::push_back(
        ((comps).clone()).bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
        (CxxVector::front(
            ((comps).clone()).bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
        ))
        .bind::<LvalueRef<Const<Chunk>>>(),
    );
}
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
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
pub fn emplace_ctor_args_7(mut pairs: Ptr<CxxVector<Pair, CxxStdAllocator<Pair>>>) {
    {
        let __init: Value<Pair> = Rc::new(RefCell::new(<Pair>::default()));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_2(__v.as_pointer(), 3);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
    };
    {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(__v.as_pointer(), 4, 5);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
    };
}
pub fn emplace_deque_8(mut queue: Ptr<Vec<Pair>>) {
    {
        let mut __tmp_2 = {
            {
                let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Pair::constructor_3(__v.as_pointer(), 6, 7);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        queue.with_mut(|__v: &mut Vec<Pair>| __v.push(__tmp_2));
    };
    {
        queue.with_mut(|__v: &mut Vec<Pair>| __v.push(<Pair>::default()));
    };
}
pub fn emplace_scalar_9(mut values: Ptr<CxxVector<i64, CxxStdAllocator<i64>>>, x: i32) {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    {
        let __init: Value<i64> = Rc::new(RefCell::new(0_i64));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((values).clone()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            (RvalueRef::<i64>::bind(__init.as_pointer()),),
        )
    };
    ({
        {
            let __init: Value<i64> = Rc::new(RefCell::new(((*x.borrow()) as i64)));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((values).clone()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                (RvalueRef::<i64>::bind(__init.as_pointer()),),
            )
        }
    });
}
pub fn emplace_ref_through_ptr_10(mut pairs: Ptr<CxxVector<Pair, CxxStdAllocator<Pair>>>) {
    let p: Ptr<Pair> = {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(__v.as_pointer(), 1, 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
    };
    field!(p, second).write(3);
    {
        field!(
            {
                let __init: Value<Pair> = Rc::new(RefCell::new({
                    let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Pair::constructor_2(__v.as_pointer(), 4);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }));
                object!(@guard __init);
                CxxVector::emplace_back(
                    ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                    (RvalueRef::<Pair>::bind(__init.as_pointer()),),
                )
            },
            second
        )
        .with_mut(|__v| *__v = *__v + 1)
    };
}
pub fn emplace_addr_11(values: Ptr<CxxVector<i32, CxxStdAllocator<i32>>>) -> Ptr<i32> {
    return ({
        let __init: Value<i32> = Rc::new(RefCell::new(9));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((values).clone()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (RvalueRef::<i32>::bind(__init.as_pointer()),),
        )
    });
}
pub fn emplace_self_reads_12(
    mut values: Ptr<CxxVector<i64, CxxStdAllocator<i64>>>,
    mut pairs: Ptr<CxxVector<Pair, CxxStdAllocator<Pair>>>,
) {
    {
        let __init: Value<i64> = Rc::new(RefCell::new(
            ((CxxVector::size(
                ((values).clone()).bind::<LvalueRef<Const<CxxVector<i64, CxxStdAllocator<i64>>>>>(),
            )) as i64),
        ));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((values).clone()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            (RvalueRef::<i64>::bind(__init.as_pointer()),),
        )
    };
    ({
        {
            let __init: Value<Pair> = Rc::new(RefCell::new(
                (*CxxVector::element(
                    ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                    0_usize,
                )
                .upgrade()
                .deref()),
            ));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                (RvalueRef::<Pair>::bind(__init.as_pointer()),),
            )
        }
    });
    {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(
                __v.as_pointer(),
                CxxVector::back(
                    ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                )
                .with(|__s| __s.first),
                ((CxxVector::size(
                    ((pairs).clone())
                        .bind::<LvalueRef<Const<CxxVector<Pair, CxxStdAllocator<Pair>>>>>(),
                )) as i32),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((pairs).clone()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
    };
}
pub fn emplace_ref_self_read_13(values: Ptr<CxxVector<i64, CxxStdAllocator<i64>>>) -> Ptr<i64> {
    return {
        let __init: Value<i64> = Rc::new(RefCell::new(
            (CxxVector::front(
                ((values).clone()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            )
            .read()),
        ));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((values).clone()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            (RvalueRef::<i64>::bind(__init.as_pointer()),),
        )
    };
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[byte_size(32)]
pub struct Bytes {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<
        CxxVector<u8, CxxStdAllocator<u8>>,
        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
    >,
    #[offset(24)]
    #[byte_size(3)]
    #[array_len(3)]
    pub b: Box<[u8]>,
}
impl Bytes {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Bytes {
    fn default() -> Self {
        {
            Bytes {
                v: {
                    object!(
                        __v,
                        CxxVector<
                            CxxVector<u8, CxxStdAllocator<u8>>,
                            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                        >
                    );
                    move_constructed(&__v.as_pointer())
                },
                b: (0..3).map(|_| 0_u8).collect::<Box<[u8]>>(),
            }
        }
    }
}
pub fn emplace_from_element_14(
    mut v: Ptr<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    >,
) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(CxxVector::data(
        (CxxVector::element(
            ((v).clone()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >>(),
            0_usize,
        ))
        .bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
    )));
    {
        let __init: Value<CxxVector<u8, CxxStdAllocator<u8>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >);
            CxxVector::insert_iterators(
                LvalueRef::bind(__v.as_pointer()),
                CxxVector::end(LvalueRef::bind(__v.as_pointer())),
                ({ (*p.borrow()).clone() }),
                (*p.borrow()).offset((3) as isize),
            );
            move_constructed(&__v.as_pointer())
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((v).clone()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >>(),
            (RvalueRef::<CxxVector<u8, CxxStdAllocator<u8>>>::bind(
                __init.as_pointer(),
            ),),
        )
    };
}
#[derive(Clone, CppRecord, VaArg, Trivial, Conversions)]
#[conversions(copy, move)]
#[byte_size(24)]
pub struct Plain {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(2)]
    pub b: Box<[f64]>,
}
pub fn emplace_plain_15(mut v: Ptr<CxxVector<Plain, CxxStdAllocator<Plain>>>) {
    let p: Value<Plain> = Rc::new(RefCell::new(Plain {
        a: 1,
        b: Box::new([2_f64, 3_f64]),
    }));
    ({
        {
            let __init: Value<Plain> = Rc::new(RefCell::new((*p.borrow()).clone()));
            object!(@guard __init);
            CxxVector::emplace_back(
                ((v).clone()).bind::<LvalueRef<CxxVector<Plain, CxxStdAllocator<Plain>>>>(),
                (RvalueRef::<Plain>::bind(__init.as_pointer()),),
            )
        }
    });
}
thread_local!(
    pub static all_counted_16: Value<Ptr<CxxVector<Counted, CxxStdAllocator<Counted>>>> =
        Rc::new(RefCell::new(Ptr::<
            CxxVector<Counted, CxxStdAllocator<Counted>>,
        >::null()));
);
#[derive(Copy, Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, explicit, i32)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub seen: usize,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, seen).write(CxxVector::size(
            ({ (*all_counted_16.with(Value::clone).borrow()).clone() })
                .bind::<LvalueRef<Const<CxxVector<Counted, CxxStdAllocator<Counted>>>>>(),
        ));
    }
}
impl Counted {}
pub fn emplace_counted_17(mut v: Ptr<CxxVector<Counted, CxxStdAllocator<Counted>>>) {
    {
        let __init: Value<Counted> = Rc::new(RefCell::new({
            let __v: Value<Counted> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Counted::constructor_1(__v.as_pointer(), 1);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((v).clone()).bind::<LvalueRef<CxxVector<Counted, CxxStdAllocator<Counted>>>>(),
            (RvalueRef::<Counted>::bind(__init.as_pointer()),),
        )
    };
}
pub fn emplace_from_sibling_18(mut s: Ptr<Bytes>) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(array_field_ptr!(s, b)));
    let mut v: Ptr<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    > = (field_ptr!(s, v));
    {
        let __init: Value<CxxVector<u8, CxxStdAllocator<u8>>> = Rc::new(RefCell::new({
            object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >);
            CxxVector::insert_iterators(
                LvalueRef::bind(__v.as_pointer()),
                CxxVector::end(LvalueRef::bind(__v.as_pointer())),
                ({ (*p.borrow()).clone() }),
                (*p.borrow()).offset((3) as isize),
            );
            move_constructed(&__v.as_pointer())
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            ((v).clone()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >>(),
            (RvalueRef::<CxxVector<u8, CxxStdAllocator<u8>>>::bind(
                __init.as_pointer(),
            ),),
        )
    };
}
pub fn push_addresses_19(
    mut dest: Ptr<CxxVector<Ptr<Chunk>, CxxStdAllocator<Ptr<Chunk>>>>,
    chunks: Ptr<CxxVector<Chunk, CxxStdAllocator<Chunk>>>,
) {
    'loop_: for chunk in IterRange::new(
        CxxVector::begin(
            ((chunks).clone()).bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
        ),
        CxxVector::end(
            ((chunks).clone()).bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
        ),
    ) {
        let chunk: Ptr<Chunk> = chunk.iter_deref();
        ({
            let __tmp_3: Value<Ptr<Chunk>> = Rc::new(RefCell::new((chunk).clone()));
            CxxVector::push_back_rvalue(
                ((dest).clone())
                    .bind::<LvalueRef<CxxVector<Ptr<Chunk>, CxxStdAllocator<Ptr<Chunk>>>>>(),
                (__tmp_3.as_pointer()).bind::<RvalueRef<Ptr<Chunk>>>(),
            )
        });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let vecs: Value<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    > = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector<
                CxxVector<u8, CxxStdAllocator<u8>>,
                CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
            >
        );
        move_constructed(&__v.as_pointer())
    }));
    ({ push_param_0((vecs.as_pointer())) });
    assert!(
        (CxxVector::size((vecs.as_pointer()).bind::<LvalueRef<
            Const<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >,
        >>())
            == 1_usize)
    );
    assert!(CxxVector::empty(
        (CxxVector::element(
            (vecs.as_pointer()).bind::<LvalueRef<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >>(),
            0_usize
        ))
        .bind::<LvalueRef<Const<CxxVector<u8, CxxStdAllocator<u8>>>>>()
    ));
    let jpg: Value<JPEGData> = Rc::new(RefCell::new(<JPEGData>::default()));
    ({ push_local_from_field_1((jpg.as_pointer()), true) });
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), com_data)).bind::<LvalueRef<
            Const<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >,
        >>())
            == 1_usize)
    );
    assert!(
        (CxxVector::size(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind::<LvalueRef<
                    CxxVector<
                        CxxVector<u8, CxxStdAllocator<u8>>,
                        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
            .bind::<LvalueRef<Const<CxxVector<u8, CxxStdAllocator<u8>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind::<LvalueRef<
                    CxxVector<
                        CxxVector<u8, CxxStdAllocator<u8>>,
                        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
            .bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            0_usize
        )
        .read()) as i32)
            == 1)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind::<LvalueRef<
                    CxxVector<
                        CxxVector<u8, CxxStdAllocator<u8>>,
                        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
            .bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            1_usize
        )
        .read()) as i32)
            == 2)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), com_data)).bind::<LvalueRef<
                    CxxVector<
                        CxxVector<u8, CxxStdAllocator<u8>>,
                        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
            .bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            2_usize
        )
        .read()) as i32)
            == 3)
    );
    assert!(CxxVector::empty(
        (field_ptr!(jpg.as_pointer(), app_data)).bind::<LvalueRef<
            Const<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >,
        >>()
    ));
    let chunks: Value<CxxVector<Chunk, CxxStdAllocator<Chunk>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Chunk , CxxStdAllocator<Chunk > >);
        move_constructed(&__v.as_pointer())
    }));
    ({ shrink_through_ptr_2((chunks.as_pointer())) });
    assert!(CxxVector::empty(
        (chunks.as_pointer()).bind::<LvalueRef<Const<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>>()
    ));
    let w: Value<Writer> = Rc::new(RefCell::new(<Writer>::default()));
    (*w.borrow_mut()).chunk.data = 42;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_push_move_3((w.as_pointer())) });
    assert!(
        (CxxVector::size(
            (chunks.as_pointer())
                .bind::<LvalueRef<Const<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>>()
        ) == 1_usize)
    );
    assert!(
        (CxxVector::element(
            (chunks.as_pointer()).bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
            0_usize
        )
        .with(|__s| __s.data)
            == 42)
    );
    ({ emplace_local_from_field_4((jpg.as_pointer()), false) });
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), app_data)).bind::<LvalueRef<
            Const<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >,
        >>())
            == 1_usize)
    );
    assert!(
        (CxxVector::size(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind::<LvalueRef<
                    CxxVector<
                        CxxVector<u8, CxxStdAllocator<u8>>,
                        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
            .bind::<LvalueRef<Const<CxxVector<u8, CxxStdAllocator<u8>>>>>()
        ) == 3_usize)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind::<LvalueRef<
                    CxxVector<
                        CxxVector<u8, CxxStdAllocator<u8>>,
                        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
            .bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            0_usize
        )
        .read()) as i32)
            == 1)
    );
    assert!(
        (((CxxVector::element(
            (CxxVector::element(
                (field_ptr!(jpg.as_pointer(), app_data)).bind::<LvalueRef<
                    CxxVector<
                        CxxVector<u8, CxxStdAllocator<u8>>,
                        CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
            .bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
            2_usize
        )
        .read()) as i32)
            == 3)
    );
    assert!(
        (CxxVector::size((field_ptr!(jpg.as_pointer(), com_data)).bind::<LvalueRef<
            Const<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >,
        >>())
            == 1_usize)
    );
    (*w.borrow_mut()).chunk.data = 99;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_emplace_move_5((w.as_pointer())) });
    assert!(
        (CxxVector::size(
            (chunks.as_pointer())
                .bind::<LvalueRef<Const<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>>()
        ) == 2_usize)
    );
    assert!(
        (CxxVector::element(
            (chunks.as_pointer()).bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
            1_usize
        )
        .with(|__s| __s.data)
            == 99)
    );
    ({ self_ref_push_6((chunks.as_pointer())) });
    assert!(
        (CxxVector::size(
            (chunks.as_pointer())
                .bind::<LvalueRef<Const<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>>()
        ) == 3_usize)
    );
    assert!(
        (CxxVector::element(
            (chunks.as_pointer()).bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
            2_usize
        )
        .with(|__s| __s.data)
            == 42)
    );
    let pairs: Value<CxxVector<Pair, CxxStdAllocator<Pair>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Pair , CxxStdAllocator<Pair > >);
        move_constructed(&__v.as_pointer())
    }));
    ({ emplace_ctor_args_7((pairs.as_pointer())) });
    assert!(
        (CxxVector::size(
            (pairs.as_pointer()).bind::<LvalueRef<Const<CxxVector<Pair, CxxStdAllocator<Pair>>>>>()
        ) == 3_usize)
    );
    assert!(
        (CxxVector::element(
            (pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            0_usize
        )
        .with(|__s| __s.first)
            == -1_i32)
            && (CxxVector::element(
                (pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                0_usize
            )
            .with(|__s| __s.second)
                == -1_i32)
    );
    assert!(
        (CxxVector::element(
            (pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            1_usize
        )
        .with(|__s| __s.first)
            == 3)
            && (CxxVector::element(
                (pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                1_usize
            )
            .with(|__s| __s.second)
                == 0)
    );
    assert!(
        (CxxVector::element(
            (pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            2_usize
        )
        .with(|__s| __s.first)
            == 4)
            && (CxxVector::element(
                (pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                2_usize
            )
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
    let values: Value<CxxVector<i64, CxxStdAllocator<i64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i64 , CxxStdAllocator<i64 > >);
        move_constructed(&__v.as_pointer())
    }));
    ({ emplace_scalar_9((values.as_pointer()), 7) });
    assert!(
        (CxxVector::size(
            (values.as_pointer()).bind::<LvalueRef<Const<CxxVector<i64, CxxStdAllocator<i64>>>>>()
        ) == 2_usize)
    );
    assert!(
        ((CxxVector::element(
            (values.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            0_usize
        )
        .read())
            == 0_i64)
    );
    assert!(
        ((CxxVector::element(
            (values.as_pointer()).bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
            1_usize
        )
        .read())
            == 7_i64)
    );
    let ints: Value<CxxVector<i32, CxxStdAllocator<i32>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i32 , CxxStdAllocator<i32 > >);
        move_constructed(&__v.as_pointer())
    }));
    {
        let __init: Value<i32> = Rc::new(RefCell::new(0));
        object!(@guard __init);
        CxxVector::emplace_back(
            (ints.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (RvalueRef::<i32>::bind(__init.as_pointer()),),
        )
    };
    let r: Ptr<i32> = {
        let __init: Value<i32> = Rc::new(RefCell::new(1));
        object!(@guard __init);
        CxxVector::emplace_back(
            (ints.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
            (RvalueRef::<i32>::bind(__init.as_pointer()),),
        )
    };
    r.write(5);
    let mut q: Ptr<i32> = ({ emplace_addr_11(ints.as_pointer()) });
    {
        q.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ((CxxVector::size(
            (ints.as_pointer()).bind::<LvalueRef<Const<CxxVector<i32, CxxStdAllocator<i32>>>>>()
        ) == 3_usize)
            && ((CxxVector::element(
                (ints.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                1_usize
            )
            .read())
                == 5))
            && ((CxxVector::element(
                (ints.as_pointer()).bind::<LvalueRef<CxxVector<i32, CxxStdAllocator<i32>>>>(),
                2_usize
            )
            .read())
                == 10)
    );
    let ints_queue: Value<Vec<i32>> = Rc::new(RefCell::new(Vec::new()));
    {
        {
            (*ints_queue.borrow_mut()).push(2);
            let __n = (*ints_queue.borrow()).len() - 1;
            ints_queue.decay().offset((__n) as isize)
        }
        .with_mut(|__v| *__v = *__v + 3)
    };
    assert!(((ints_queue.decay().read()) == 5));
    let more_pairs: Value<CxxVector<Pair, CxxStdAllocator<Pair>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Pair , CxxStdAllocator<Pair > >);
        move_constructed(&__v.as_pointer())
    }));
    ({ emplace_ref_through_ptr_10((more_pairs.as_pointer())) });
    assert!(
        (CxxVector::element(
            (more_pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            0_usize
        )
        .with(|__s| __s.first)
            == 1)
            && (CxxVector::element(
                (more_pairs.as_pointer())
                    .bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                0_usize
            )
            .with(|__s| __s.second)
                == 3)
    );
    assert!(
        (CxxVector::element(
            (more_pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            1_usize
        )
        .with(|__s| __s.first)
            == 4)
            && (CxxVector::element(
                (more_pairs.as_pointer())
                    .bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                1_usize
            )
            .with(|__s| __s.second)
                == 1)
    );
    let self_values: Value<CxxVector<i64, CxxStdAllocator<i64>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<i64 , CxxStdAllocator<i64 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 7_i64 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<i64 >>>(),) ));
        move_constructed(&__v.as_pointer())
    }));
    let self_pairs: Value<CxxVector<Pair, CxxStdAllocator<Pair>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Pair , CxxStdAllocator<Pair > >);
        move_constructed(&__v.as_pointer())
    }));
    {
        let __init: Value<Pair> = Rc::new(RefCell::new({
            let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Pair::constructor_3(__v.as_pointer(), 1, 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        object!(@guard __init);
        CxxVector::emplace_back(
            (self_pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(__init.as_pointer()),),
        )
    };
    ({ emplace_self_reads_12((self_values.as_pointer()), (self_pairs.as_pointer())) });
    {
        ({ emplace_ref_self_read_13(self_values.as_pointer()) }).with_mut(|__v| *__v = *__v + 1_i64)
    };
    assert!(
        ((CxxVector::size(
            (self_values.as_pointer())
                .bind::<LvalueRef<Const<CxxVector<i64, CxxStdAllocator<i64>>>>>()
        ) == 3_usize)
            && ((CxxVector::element(
                (self_values.as_pointer())
                    .bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                1_usize
            )
            .read())
                == 1_i64))
            && ((CxxVector::element(
                (self_values.as_pointer())
                    .bind::<LvalueRef<CxxVector<i64, CxxStdAllocator<i64>>>>(),
                2_usize
            )
            .read())
                == 8_i64)
    );
    assert!(
        (CxxVector::element(
            (self_pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            1_usize
        )
        .with(|__s| __s.first)
            == 1)
            && (CxxVector::element(
                (self_pairs.as_pointer())
                    .bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                1_usize
            )
            .with(|__s| __s.second)
                == 4)
    );
    assert!(
        (CxxVector::element(
            (self_pairs.as_pointer()).bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
            2_usize
        )
        .with(|__s| __s.first)
            == 1)
            && (CxxVector::element(
                (self_pairs.as_pointer())
                    .bind::<LvalueRef<CxxVector<Pair, CxxStdAllocator<Pair>>>>(),
                2_usize
            )
            .with(|__s| __s.second)
                == 4)
    );
    let rows: Value<
        CxxVector<
            CxxVector<u8, CxxStdAllocator<u8>>,
            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
        >,
    > = Rc::new(RefCell::new({
        object!(
            __v,
            CxxVector<
                CxxVector<u8, CxxStdAllocator<u8>>,
                CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
            >,
            |__this| {
                Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ {object!(__v, CxxVector<u8 , CxxStdAllocator<u8 > >, |__this| Constructor::constructor( __this, ((Rc::new(RefCell::new(CxxInitializerList::new([ 1_u8 , 2_u8 , 3_u8 , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<u8 >>>(),) )); move_constructed(&__v.as_pointer())} , ] ) )).as_pointer()).bind::<ParameterObject<CxxInitializerList<CxxVector<u8 , CxxStdAllocator<u8 > > >>>(),) )
            }
        );
        move_constructed(&__v.as_pointer())
    }));
    ({ emplace_from_element_14((rows.as_pointer())) });
    assert!(
        (CxxVector::size((rows.as_pointer()).bind::<LvalueRef<
            Const<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >,
        >>())
            == 2_usize)
            && (((CxxVector::element(
                (CxxVector::element(
                    (rows.as_pointer()).bind::<LvalueRef<
                        CxxVector<
                            CxxVector<u8, CxxStdAllocator<u8>>,
                            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                        >,
                    >>(),
                    1_usize
                ))
                .bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
                2_usize
            )
            .read()) as i32)
                == 3)
    );
    let bytes: Value<Bytes> = Rc::new(RefCell::new(Bytes {
        v: {
            object!(
                __v,
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >
            );
            move_constructed(&__v.as_pointer())
        },
        b: Box::new([4_u8, 5_u8, 6_u8]),
    }));
    ({ emplace_from_sibling_18((bytes.as_pointer())) });
    assert!(
        (CxxVector::size((field_ptr!(bytes.as_pointer(), v)).bind::<LvalueRef<
            Const<
                CxxVector<
                    CxxVector<u8, CxxStdAllocator<u8>>,
                    CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                >,
            >,
        >>())
            == 1_usize)
            && (((CxxVector::element(
                (CxxVector::element(
                    (field_ptr!(bytes.as_pointer(), v)).bind::<LvalueRef<
                        CxxVector<
                            CxxVector<u8, CxxStdAllocator<u8>>,
                            CxxStdAllocator<CxxVector<u8, CxxStdAllocator<u8>>>,
                        >,
                    >>(),
                    0_usize
                ))
                .bind::<LvalueRef<CxxVector<u8, CxxStdAllocator<u8>>>>(),
                2_usize
            )
            .read()) as i32)
                == 6)
    );
    let plains: Value<CxxVector<Plain, CxxStdAllocator<Plain>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Plain , CxxStdAllocator<Plain > >);
        move_constructed(&__v.as_pointer())
    }));
    ({ emplace_plain_15((plains.as_pointer())) });
    assert!(
        (CxxVector::element(
            (plains.as_pointer()).bind::<LvalueRef<CxxVector<Plain, CxxStdAllocator<Plain>>>>(),
            0_usize
        )
        .with(|__s| __s.a)
            == 1)
            && ((array_elem!(
                CxxVector::element(
                    (plains.as_pointer())
                        .bind::<LvalueRef<CxxVector<Plain, CxxStdAllocator<Plain>>>>(),
                    0_usize
                ),
                b,
                1
            )
            .read())
                == 3_f64)
    );
    let counted: Value<CxxVector<Counted, CxxStdAllocator<Counted>>> = Rc::new(RefCell::new({
        object!(__v, CxxVector<Counted , CxxStdAllocator<Counted > >);
        move_constructed(&__v.as_pointer())
    }));
    all_counted_16.with(|rc| *rc.borrow_mut() = (counted.as_pointer()));
    ({ emplace_counted_17((counted.as_pointer())) });
    ({ emplace_counted_17((counted.as_pointer())) });
    assert!(
        (CxxVector::element(
            (counted.as_pointer())
                .bind::<LvalueRef<CxxVector<Counted, CxxStdAllocator<Counted>>>>(),
            0_usize
        )
        .with(|__s| __s.seen)
            == 0_usize)
            && (CxxVector::element(
                (counted.as_pointer())
                    .bind::<LvalueRef<CxxVector<Counted, CxxStdAllocator<Counted>>>>(),
                1_usize
            )
            .with(|__s| __s.seen)
                == 1_usize)
    );
    let pointers: Value<CxxVector<Ptr<Chunk>, CxxStdAllocator<Ptr<Chunk>>>> =
        Rc::new(RefCell::new({
            object!(__v, CxxVector<Ptr<Chunk>, CxxStdAllocator<Ptr<Chunk>>>);
            move_constructed(&__v.as_pointer())
        }));
    ({ push_addresses_19((pointers.as_pointer()), chunks.as_pointer()) });
    assert!(
        ((CxxVector::size(
            (pointers.as_pointer())
                .bind::<LvalueRef<Const<CxxVector<Ptr<Chunk>, CxxStdAllocator<Ptr<Chunk>>>>>>()
        ) == 3_usize)
            && ((CxxVector::element(
                (pointers.as_pointer())
                    .bind::<LvalueRef<CxxVector<Ptr<Chunk>, CxxStdAllocator<Ptr<Chunk>>>>>(),
                0_usize
            )
            .read())
                == (CxxVector::element(
                    (chunks.as_pointer())
                        .bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
                    0_usize
                ))))
            && ((CxxVector::element(
                (pointers.as_pointer())
                    .bind::<LvalueRef<CxxVector<Ptr<Chunk>, CxxStdAllocator<Ptr<Chunk>>>>>(),
                2_usize
            )
            .read())
                == (CxxVector::element(
                    (chunks.as_pointer())
                        .bind::<LvalueRef<CxxVector<Chunk, CxxStdAllocator<Chunk>>>>(),
                    2_usize
                )))
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = all_counted_16.with(|_| ());
}

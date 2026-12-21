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
pub struct Chunk {
    pub data: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Writer {
    pub output: *mut CxxVector<Chunk>,
    pub chunk: Chunk,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct JPEGData {
    pub com_data: CxxVector<CxxVector<u8>>,
    pub app_data: CxxVector<CxxVector<u8>>,
}
impl JPEGData {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<JPEGData>) {
        let _a0 = (_a0.as_ptr() as *mut JPEGData);
        Constructor::construct(
            (&raw mut (*this).com_data),
            ((&mut (*_a0).com_data).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).app_data),
            ((&mut (*_a0).app_data).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).com_data), ());
        Constructor::construct((&raw mut (*this).app_data), ());
    }
}
pub unsafe fn push_param_0(mut dest: *mut CxxVector<CxxVector<u8>>) {
    {
        temporary!(__tmp_0: CxxVector<u8> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (dest).bind_lvalue(),
            (temporary!(__tmp_0, Constructor::construct((&raw mut __tmp_0), ()))).bind_rvalue(),
        )
    };
}
pub unsafe fn push_local_from_field_1(mut jpg: *mut JPEGData, mut cond: bool) {
    let mut head: [u8; 3] = [1_u8, 2_u8, 3_u8];
    let mut dest: *mut CxxVector<CxxVector<u8>> = std::ptr::null_mut();
    if cond {
        dest = (&mut (*jpg).com_data as *mut CxxVector<CxxVector<u8>>);
    } else {
        dest = (&mut (*jpg).app_data as *mut CxxVector<CxxVector<u8>>);
    }
    {
        temporary!(__tmp_2: *mut u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: CxxVector<u8> = ZeroInitialization::zero_init());
        CxxVector::push_back_rvalue(
            (dest).bind_lvalue(),
            (temporary!(__tmp_1, {
                Constructor::construct((&raw mut __tmp_1), ());
                let mut __pos =
                    CxxVector::<u8, CxxAllocator<u8>>::end((&raw mut __tmp_1).bind_lvalue());
                CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                    (&raw mut __tmp_1).bind_lvalue(),
                    ParameterObject::bind(&raw mut __pos),
                    (temporary!(__tmp_2 = head.as_mut_ptr())).bind_parameter_object(),
                    (temporary!(__tmp_3 = head.as_mut_ptr().offset((3) as isize)))
                        .bind_parameter_object(),
                );
            }))
            .bind_rvalue(),
        )
    };
}
pub unsafe fn shrink_through_ptr_2(mut comps: *mut CxxVector<Chunk>) {
    CxxVector::shrink_to_fit((comps).bind_lvalue());
}
pub unsafe fn nested_push_move_3(mut bw: *mut Writer) {
    CxxVector::push_back_rvalue(
        ((*bw).output).bind_lvalue(),
        (&mut (*bw).chunk).bind_rvalue(),
    );
}
pub unsafe fn emplace_local_from_field_4(mut jpg: *mut JPEGData, mut cond: bool) {
    let mut head: [u8; 3] = [1_u8, 2_u8, 3_u8];
    let mut dest: *mut CxxVector<CxxVector<u8>> = std::ptr::null_mut();
    if cond {
        dest = (&mut (*jpg).com_data as *mut CxxVector<CxxVector<u8>>);
    } else {
        dest = (&mut (*jpg).app_data as *mut CxxVector<CxxVector<u8>>);
    }
    {
        temporary!(__tmp_4: *mut u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: *mut u8 = ZeroInitialization::zero_init());
        {
            let mut __init: CxxVector<u8> = {
                let mut __v: CxxVector<u8> = ZeroInitialization::zero_init();
                {
                    Constructor::construct((&raw mut __v), ());
                    let mut __pos =
                        CxxVector::<u8, CxxAllocator<u8>>::end((&raw mut __v).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (&raw mut __v).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_4 = head.as_mut_ptr())).bind_parameter_object(),
                        (temporary!(__tmp_5 = head.as_mut_ptr().offset((3) as isize)))
                            .bind_parameter_object(),
                    );
                };
                __v
            };
            let __elem = CxxVector::emplace_back(
                (dest).bind_lvalue(),
                (RvalueRef::<CxxVector<u8>>::bind(&raw mut __init),),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
            __elem
        }
    };
}
pub unsafe fn nested_emplace_move_5(mut bw: *mut Writer) {
    {
        let mut __init: Chunk = (*bw).chunk;
        let __elem = CxxVector::emplace_back(
            ((*bw).output).bind_lvalue(),
            (RvalueRef::<Chunk>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
}
pub unsafe fn self_ref_push_6(mut comps: *mut CxxVector<Chunk>) {
    CxxVector::push_back(
        (comps).bind_lvalue(),
        ((CxxVector::front((comps).bind_lvalue())).as_ptr() as *mut Chunk).bind_lvalue_const(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
impl Pair {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut a: i32) {
        (&raw mut (*this).first).write(a);
        (&raw mut (*this).second).write(0);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).first).write(a);
        (&raw mut (*this).second).write(((b) * (2)));
    }
}
impl Default for Pair {
    fn default() -> Self {
        unsafe {
            Pair {
                first: -1_i32,
                second: -1_i32,
            }
        }
    }
}
pub unsafe fn emplace_ctor_args_7(mut pairs: *mut CxxVector<Pair>) {
    {
        let mut __init: Pair = <Pair>::default();
        let __elem = CxxVector::emplace_back(
            (pairs).bind_lvalue(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_2(&raw mut __v, 3);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (pairs).bind_lvalue(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(&raw mut __v, 4, 5);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (pairs).bind_lvalue(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
}
pub unsafe fn emplace_deque_8(mut queue: *mut Vec<Pair>) {
    (*queue)
        .push_mut({
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(&raw mut __v, 6, 7);
            __v
        })
        .bind_lvalue();
    (*queue).push_mut(<Pair>::default()).bind_lvalue();
}
pub unsafe fn emplace_scalar_9(mut values: *mut CxxVector<i64>, mut x: i32) {
    {
        let mut __init: i64 = 0_i64;
        let __elem = CxxVector::emplace_back(
            (values).bind_lvalue(),
            (RvalueRef::<i64>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    {
        let mut __init: i64 = (x as i64);
        let __elem = CxxVector::emplace_back(
            (values).bind_lvalue(),
            (RvalueRef::<i64>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
}
pub unsafe fn emplace_ref_through_ptr_10(mut pairs: *mut CxxVector<Pair>) {
    let p: *mut Pair = (({
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(&raw mut __v, 1, 2);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (pairs).bind_lvalue(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    })
    .as_ptr() as *mut Pair);
    (*p).second = 3;
    (*(({
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_2(&raw mut __v, 4);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (pairs).bind_lvalue(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    })
    .as_ptr() as *mut Pair))
        .second += 1;
}
pub unsafe fn emplace_addr_11(values: LvalueRef<CxxVector<i32>>) -> *mut i32 {
    let values = (values.as_ptr() as *mut CxxVector<i32>);
    return (({
        let mut __init: i32 = 9;
        let __elem = CxxVector::emplace_back(
            (values).bind_lvalue(),
            (RvalueRef::<i32>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    })
    .as_ptr() as *mut i32);
}
pub unsafe fn emplace_self_reads_12(
    mut values: *mut CxxVector<i64>,
    mut pairs: *mut CxxVector<Pair>,
) {
    {
        let mut __init: i64 =
            ((CxxVector::size(((values).cast_const()).bind_lvalue_const())) as i64);
        let __elem = CxxVector::emplace_back(
            (values).bind_lvalue(),
            (RvalueRef::<i64>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    {
        let mut __init: Pair =
            (*((CxxVector::element((pairs).bind_lvalue(), (0_usize))).as_ptr() as *mut Pair));
        let __elem = CxxVector::emplace_back(
            (pairs).bind_lvalue(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(
                &raw mut __v,
                (*((CxxVector::back((pairs).bind_lvalue())).as_ptr() as *mut Pair)).first,
                ((CxxVector::size(((pairs).cast_const()).bind_lvalue_const())) as i32),
            );
            __v
        };
        let __elem = CxxVector::emplace_back(
            (pairs).bind_lvalue(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
}
pub unsafe fn emplace_ref_self_read_13(values: LvalueRef<CxxVector<i64>>) -> LvalueRef<i64> {
    let values = (values.as_ptr() as *mut CxxVector<i64>);
    return LvalueRef::bind(
        (({
            let mut __init: i64 = (CxxVector::front((values).bind_lvalue()).read());
            let __elem = CxxVector::emplace_back(
                (values).bind_lvalue(),
                (RvalueRef::<i64>::bind(&raw mut __init),),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
            __elem
        })
        .as_ptr() as *mut i64),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Bytes {
    pub v: CxxVector<CxxVector<u8>>,
    pub b: [u8; 3],
}
impl Bytes {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Bytes>) {
        let _a0 = (_a0.as_ptr() as *mut Bytes);
        Constructor::construct((&raw mut (*this).v), ((&mut (*_a0).v).bind_rvalue(),));
        (&raw mut (*this).b).write(std::array::from_fn::<_, 3, _>(|__i: usize| (*_a0).b[(__i)]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).v), ());
        (&raw mut (*this).b).write([0_u8; 3]);
    }
}
pub unsafe fn emplace_from_element_14(mut v: *mut CxxVector<CxxVector<u8>>) {
    let mut p: *mut u8 = CxxVector::data(
        ((CxxVector::element((v).bind_lvalue(), (0_usize))).as_ptr() as *mut CxxVector<u8>)
            .bind_lvalue(),
    );
    {
        temporary!(__tmp_6: *mut u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *mut u8 = ZeroInitialization::zero_init());
        {
            let mut __init: CxxVector<u8> = {
                let mut __v: CxxVector<u8> = ZeroInitialization::zero_init();
                {
                    Constructor::construct((&raw mut __v), ());
                    let mut __pos =
                        CxxVector::<u8, CxxAllocator<u8>>::end((&raw mut __v).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (&raw mut __v).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_6 = p)).bind_parameter_object(),
                        (temporary!(__tmp_7 = p.offset((3) as isize))).bind_parameter_object(),
                    );
                };
                __v
            };
            let __elem = CxxVector::emplace_back(
                (v).bind_lvalue(),
                (RvalueRef::<CxxVector<u8>>::bind(&raw mut __init),),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
            __elem
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Plain {
    pub a: i32,
    pub b: [f64; 2],
}
pub unsafe fn emplace_plain_15(mut v: *mut CxxVector<Plain>) {
    let mut p: Plain = Plain {
        a: 1,
        b: [2_f64, 3_f64],
    };
    {
        let mut __init: Plain = p;
        let __elem = CxxVector::emplace_back(
            (v).bind_lvalue(),
            (RvalueRef::<Plain>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
}
pub static mut all_counted_16: std::cell::LazyCell<*mut CxxVector<Counted>> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Counted {
    pub seen: usize,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).seen).write(CxxVector::size(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut all_counted_16)).cast_const())
                .bind_lvalue_const(),
        ));
    }
}
impl Counted {}
pub unsafe fn emplace_counted_17(mut v: *mut CxxVector<Counted>) {
    {
        let mut __init: Counted = {
            let mut __v: Counted = ZeroInitialization::zero_init();
            Counted::constructor_1(&raw mut __v, 1);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (v).bind_lvalue(),
            (RvalueRef::<Counted>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
}
pub unsafe fn emplace_from_sibling_18(mut s: *mut Bytes) {
    let mut p: *mut u8 = (*s).b.as_mut_ptr();
    let mut v: *mut CxxVector<CxxVector<u8>> = (&mut (*s).v as *mut CxxVector<CxxVector<u8>>);
    {
        temporary!(__tmp_8: *mut u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut u8 = ZeroInitialization::zero_init());
        {
            let mut __init: CxxVector<u8> = {
                let mut __v: CxxVector<u8> = ZeroInitialization::zero_init();
                {
                    Constructor::construct((&raw mut __v), ());
                    let mut __pos =
                        CxxVector::<u8, CxxAllocator<u8>>::end((&raw mut __v).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (&raw mut __v).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_8 = p)).bind_parameter_object(),
                        (temporary!(__tmp_9 = p.offset((3) as isize))).bind_parameter_object(),
                    );
                };
                __v
            };
            let __elem = CxxVector::emplace_back(
                (v).bind_lvalue(),
                (RvalueRef::<CxxVector<u8>>::bind(&raw mut __init),),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
            __elem
        }
    };
}
pub unsafe fn push_addresses_19(
    mut dest: *mut CxxVector<*mut Chunk>,
    chunks: LvalueRef<CxxVector<Chunk>>,
) {
    let chunks = (chunks.as_ptr() as *mut CxxVector<Chunk>);
    {
        object!(__begin1, (RandomAccessIterator<Chunk>), |__begin1| {
            (__begin1).write(CxxVector::begin((chunks).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<Chunk>), |__end1| (__end1)
            .write(CxxVector::end((chunks).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let chunk: *mut Chunk =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Chunk));
            {
                temporary!(__tmp_10: *mut Chunk = ZeroInitialization::zero_init());
                CxxVector::push_back_rvalue(
                    (dest).bind_lvalue(),
                    (temporary!(__tmp_10 = (chunk))).bind_rvalue(),
                )
            };
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(vecs, (CxxVector<CxxVector<u8>>), |vecs| {
        Constructor::construct((vecs), ())
    });
    push_param_0((&mut vecs as *mut CxxVector<CxxVector<u8>>));
    assert!(((CxxVector::size((&mut vecs).bind_lvalue_const())) == (1_usize)));
    assert!(
        (CxxVector::empty(
            ((CxxVector::element((&mut vecs).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<u8>)
                .bind_lvalue_const()
        ))
    );
    object!(jpg, JPEGData::constructor_1());
    push_local_from_field_1((&mut jpg as *mut JPEGData), true);
    assert!(((CxxVector::size((&mut jpg.com_data).bind_lvalue_const())) == (1_usize)));
    assert!(
        ((CxxVector::size(
            ((CxxVector::element((&mut jpg.com_data).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<u8>)
                .bind_lvalue_const()
        )) == (3_usize))
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element((&mut jpg.com_data).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<u8>)
                .bind_lvalue(),
            (0_usize)
        )
        .read()) as i32)
            == (1))
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element((&mut jpg.com_data).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<u8>)
                .bind_lvalue(),
            (1_usize)
        )
        .read()) as i32)
            == (2))
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element((&mut jpg.com_data).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<u8>)
                .bind_lvalue(),
            (2_usize)
        )
        .read()) as i32)
            == (3))
    );
    assert!((CxxVector::empty((&mut jpg.app_data).bind_lvalue_const())));
    object!(chunks, (CxxVector<Chunk>), |chunks| Constructor::construct(
        (chunks),
        ()
    ));
    shrink_through_ptr_2((&mut chunks as *mut CxxVector<Chunk>));
    assert!((CxxVector::empty((&mut chunks).bind_lvalue_const())));
    let mut w: Writer = <Writer>::default();
    w.chunk.data = 42;
    w.output = (&mut chunks as *mut CxxVector<Chunk>);
    nested_push_move_3((&mut w as *mut Writer));
    assert!(((CxxVector::size((&mut chunks).bind_lvalue_const())) == (1_usize)));
    assert!(
        (((*((CxxVector::element((&mut chunks).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Chunk))
            .data)
            == (42))
    );
    emplace_local_from_field_4((&mut jpg as *mut JPEGData), false);
    assert!(((CxxVector::size((&mut jpg.app_data).bind_lvalue_const())) == (1_usize)));
    assert!(
        ((CxxVector::size(
            ((CxxVector::element((&mut jpg.app_data).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<u8>)
                .bind_lvalue_const()
        )) == (3_usize))
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element((&mut jpg.app_data).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<u8>)
                .bind_lvalue(),
            (0_usize)
        )
        .read()) as i32)
            == (1))
    );
    assert!(
        (((CxxVector::element(
            ((CxxVector::element((&mut jpg.app_data).bind_lvalue(), (0_usize))).as_ptr()
                as *mut CxxVector<u8>)
                .bind_lvalue(),
            (2_usize)
        )
        .read()) as i32)
            == (3))
    );
    assert!(((CxxVector::size((&mut jpg.com_data).bind_lvalue_const())) == (1_usize)));
    w.chunk.data = 99;
    w.output = (&mut chunks as *mut CxxVector<Chunk>);
    nested_emplace_move_5((&mut w as *mut Writer));
    assert!(((CxxVector::size((&mut chunks).bind_lvalue_const())) == (2_usize)));
    assert!(
        (((*((CxxVector::element((&mut chunks).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Chunk))
            .data)
            == (99))
    );
    self_ref_push_6((&mut chunks as *mut CxxVector<Chunk>));
    assert!(((CxxVector::size((&mut chunks).bind_lvalue_const())) == (3_usize)));
    assert!(
        (((*((CxxVector::element((&mut chunks).bind_lvalue(), (2_usize))).as_ptr()
            as *mut Chunk))
            .data)
            == (42))
    );
    object!(reserved, (CxxVector<Chunk>), |reserved| {
        Constructor::construct((reserved), ())
    });
    CxxVector::reserve((&mut reserved).bind_lvalue(), (2_usize));
    CxxVector::push_back(
        (&mut reserved).bind_lvalue(),
        ((CxxVector::element((&mut chunks).bind_lvalue(), (1_usize))).as_ptr() as *mut Chunk)
            .bind_lvalue_const(),
    );
    self_ref_push_6((&mut reserved as *mut CxxVector<Chunk>));
    assert!(((CxxVector::size((&mut reserved).bind_lvalue_const())) == (2_usize)));
    assert!(
        ((((*((CxxVector::element((&mut reserved).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Chunk))
            .data)
            == (99))
            && (((*((CxxVector::element((&mut reserved).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Chunk))
                .data)
                == (99)))
    );
    object!(pairs, (CxxVector<Pair>), |pairs| Constructor::construct(
        (pairs),
        ()
    ));
    emplace_ctor_args_7((&mut pairs as *mut CxxVector<Pair>));
    assert!(((CxxVector::size((&mut pairs).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((((*((CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Pair))
            .first)
            == (-1_i32))
            && (((*((CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Pair))
                .second)
                == (-1_i32)))
    );
    assert!(
        ((((*((CxxVector::element((&mut pairs).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Pair))
            .first)
            == (3))
            && (((*((CxxVector::element((&mut pairs).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Pair))
                .second)
                == (0)))
    );
    assert!(
        ((((*((CxxVector::element((&mut pairs).bind_lvalue(), (2_usize))).as_ptr()
            as *mut Pair))
            .first)
            == (4))
            && (((*((CxxVector::element((&mut pairs).bind_lvalue(), (2_usize))).as_ptr()
                as *mut Pair))
                .second)
                == (10)))
    );
    let mut queue: Vec<Pair> = Vec::new();
    let _dtor_queue = std::mem::DropGuard::new(&raw mut queue, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    emplace_deque_8((&mut queue as *mut Vec<Pair>));
    assert!(
        ((((*(((&mut (queue)[0]).bind_lvalue()).as_ptr() as *mut Pair)).first) == (6))
            && (((*(((&mut (queue)[0]).bind_lvalue()).as_ptr() as *mut Pair)).second) == (14)))
    );
    assert!(
        ((((*(({
            let __n = (queue).len() - 1;
            (&mut (queue)[__n]).bind_lvalue()
        })
        .as_ptr() as *mut Pair))
            .first)
            == (-1_i32))
            && (((*(({
                let __n = (queue).len() - 1;
                (&mut (queue)[__n]).bind_lvalue()
            })
            .as_ptr() as *mut Pair))
                .second)
                == (-1_i32)))
    );
    object!(values, (CxxVector<i64>), |values| Constructor::construct(
        (values),
        ()
    ));
    emplace_scalar_9((&mut values as *mut CxxVector<i64>), 7);
    assert!(((CxxVector::size((&mut values).bind_lvalue_const())) == (2_usize)));
    assert!(((CxxVector::element((&mut values).bind_lvalue(), (0_usize)).read()) == (0_i64)));
    assert!(((CxxVector::element((&mut values).bind_lvalue(), (1_usize)).read()) == (7_i64)));
    object!(ints, (CxxVector<i32>), |ints| Constructor::construct(
        (ints),
        ()
    ));
    {
        let mut __init: i32 = 0;
        let __elem = CxxVector::emplace_back(
            (&mut ints).bind_lvalue(),
            (RvalueRef::<i32>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    let r: *mut i32 = (({
        let mut __init: i32 = 1;
        let __elem = CxxVector::emplace_back(
            (&mut ints).bind_lvalue(),
            (RvalueRef::<i32>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    })
    .as_ptr() as *mut i32);
    (*r) = 5;
    let mut q: *mut i32 = emplace_addr_11(LvalueRef::bind(&mut ints));
    (*q) += 1;
    assert!(
        ((((CxxVector::size((&mut ints).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut ints).bind_lvalue(), (1_usize)).read()) == (5)))
            && ((CxxVector::element((&mut ints).bind_lvalue(), (2_usize)).read()) == (10)))
    );
    let mut ints_queue: Vec<i32> = Vec::new();
    let _dtor_ints_queue = std::mem::DropGuard::new(&raw mut ints_queue, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((ints_queue).push_mut(2).bind_lvalue()).as_ptr() as *mut i32)) += 3;
    assert!((((&mut (ints_queue)[0]).bind_lvalue().read()) == (5)));
    object!(more_pairs, (CxxVector<Pair>), |more_pairs| {
        Constructor::construct((more_pairs), ())
    });
    emplace_ref_through_ptr_10((&mut more_pairs as *mut CxxVector<Pair>));
    assert!(
        ((((*((CxxVector::element((&mut more_pairs).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Pair))
            .first)
            == (1))
            && (((*((CxxVector::element((&mut more_pairs).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Pair))
                .second)
                == (3)))
    );
    assert!(
        ((((*((CxxVector::element((&mut more_pairs).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Pair))
            .first)
            == (4))
            && (((*((CxxVector::element((&mut more_pairs).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Pair))
                .second)
                == (1)))
    );
    object!(self_values, (CxxVector<i64>), |self_values| {
        Constructor::construct(
            (self_values),
            (
                (&mut (CxxInitializerList::new((&mut ([7_i64]) as *const i64), 1)))
                    .bind_parameter_object(),
            ),
        )
    });
    object!(self_pairs, (CxxVector<Pair>), |self_pairs| {
        Constructor::construct((self_pairs), ())
    });
    {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(&raw mut __v, 1, 2);
            __v
        };
        let __elem = CxxVector::emplace_back(
            (&mut self_pairs).bind_lvalue(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut __init));
        __elem
    };
    emplace_self_reads_12(
        (&mut self_values as *mut CxxVector<i64>),
        (&mut self_pairs as *mut CxxVector<Pair>),
    );
    (*((emplace_ref_self_read_13(LvalueRef::bind(&mut self_values))).as_ptr() as *mut i64)) +=
        1_i64;
    assert!(
        ((((CxxVector::size((&mut self_values).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut self_values).bind_lvalue(), (1_usize)).read())
                == (1_i64)))
            && ((CxxVector::element((&mut self_values).bind_lvalue(), (2_usize)).read())
                == (8_i64)))
    );
    assert!(
        ((((*((CxxVector::element((&mut self_pairs).bind_lvalue(), (1_usize))).as_ptr()
            as *mut Pair))
            .first)
            == (1))
            && (((*((CxxVector::element((&mut self_pairs).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Pair))
                .second)
                == (4)))
    );
    assert!(
        ((((*((CxxVector::element((&mut self_pairs).bind_lvalue(), (2_usize))).as_ptr()
            as *mut Pair))
            .first)
            == (1))
            && (((*((CxxVector::element((&mut self_pairs).bind_lvalue(), (2_usize))).as_ptr()
                as *mut Pair))
                .second)
                == (4)))
    );
    object!(rows, (CxxVector<CxxVector<u8>>), |rows| {
        temporary!(__tmp_11: [ CxxVector<u8> ; 1] = ZeroInitialization::zero_init());
        Constructor::construct(
            (rows),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_11, {
                    Constructor::construct(
                        (&raw mut (*&raw mut __tmp_11)[0]),
                        ((&mut (CxxInitializerList::new(
                            (&mut ([1_u8, 2_u8, 3_u8]) as *const u8),
                            3,
                        )))
                            .bind_parameter_object(),),
                    );
                }) as *const CxxVector<u8>),
                1,
            )))
                .bind_parameter_object(),),
        )
    });
    emplace_from_element_14((&mut rows as *mut CxxVector<CxxVector<u8>>));
    assert!(
        (((CxxVector::size((&mut rows).bind_lvalue_const())) == (2_usize))
            && (((CxxVector::element(
                ((CxxVector::element((&mut rows).bind_lvalue(), (1_usize))).as_ptr()
                    as *mut CxxVector<u8>)
                    .bind_lvalue(),
                (2_usize)
            )
            .read()) as i32)
                == (3)))
    );
    object!(bytes, (Bytes), |bytes| {
        Constructor::construct((&raw mut (*bytes).v), ());
        (&raw mut (*bytes).b).write([4_u8, 5_u8, 6_u8]);
    });
    emplace_from_sibling_18((&mut bytes as *mut Bytes));
    assert!(
        (((CxxVector::size((&mut bytes.v).bind_lvalue_const())) == (1_usize))
            && (((CxxVector::element(
                ((CxxVector::element((&mut bytes.v).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut CxxVector<u8>)
                    .bind_lvalue(),
                (2_usize)
            )
            .read()) as i32)
                == (6)))
    );
    object!(plains, (CxxVector<Plain>), |plains| Constructor::construct(
        (plains),
        ()
    ));
    emplace_plain_15((&mut plains as *mut CxxVector<Plain>));
    assert!(
        ((((*((CxxVector::element((&mut plains).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Plain))
            .a)
            == (1))
            && (((*((CxxVector::element((&mut plains).bind_lvalue(), (0_usize))).as_ptr()
                as *mut Plain))
                .b[(1) as usize])
                == (3_f64)))
    );
    object!(counted, (CxxVector<Counted>), |counted| {
        Constructor::construct((counted), ())
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut all_counted_16)) =
        (&mut counted as *mut CxxVector<Counted>);
    emplace_counted_17((&mut counted as *mut CxxVector<Counted>));
    emplace_counted_17((&mut counted as *mut CxxVector<Counted>));
    assert!(
        ((((*((CxxVector::element((&mut counted).bind_lvalue(), (0_usize))).as_ptr()
            as *mut Counted))
            .seen)
            == (0_usize))
            && (((*((CxxVector::element((&mut counted).bind_lvalue(), (1_usize))).as_ptr()
                as *mut Counted))
                .seen)
                == (1_usize)))
    );
    object!(pointers, (CxxVector<*mut Chunk>), |pointers| {
        Constructor::construct((pointers), ())
    });
    push_addresses_19(
        (&mut pointers as *mut CxxVector<*mut Chunk>),
        LvalueRef::bind(&mut chunks),
    );
    assert!(
        ((((CxxVector::size((&mut pointers).bind_lvalue_const())) == (3_usize))
            && ((CxxVector::element((&mut pointers).bind_lvalue(), (0_usize)).read())
                == (&mut (*((CxxVector::element((&mut chunks).bind_lvalue(), (0_usize))).as_ptr()
                    as *mut Chunk)) as *mut Chunk)))
            && ((CxxVector::element((&mut pointers).bind_lvalue(), (2_usize)).read())
                == (&mut (*((CxxVector::element((&mut chunks).bind_lvalue(), (2_usize))).as_ptr()
                    as *mut Chunk)) as *mut Chunk)))
    );
    return 0;
}
impl Constructor<(RvalueRef<Self>,)> for Chunk {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Chunk {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Plain {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const all_counted_16);
}

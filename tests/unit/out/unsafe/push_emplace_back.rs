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
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (dest).bind_lvalue(),
        (
            &mut head,
            <RvalueRef<*mut u8>>::bind(&mut (head.as_mut_ptr().offset((3) as isize))),
        ),
    );
}
pub unsafe fn nested_emplace_move_5(mut bw: *mut Writer) {
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        ((*bw).output).bind_lvalue(),
        (<RvalueRef<Chunk>>::bind(&mut (*bw).chunk),),
    );
}
pub unsafe fn self_ref_push_6(mut comps: *mut CxxVector<Chunk>) {
    CxxVector::push_back(
        (comps).bind_lvalue(),
        (&mut *CxxVector::front((comps).bind_lvalue())).bind_lvalue_const(),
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
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>((pairs).bind_lvalue(), ());
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (pairs).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (3)),),
    );
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (pairs).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (4)),
            <RvalueRef<i32>>::bind(&mut (5)),
        ),
    );
}
pub unsafe fn emplace_deque_8(mut queue: *mut Vec<Pair>) {
    deque_emplace_back::<Pair, CxxAllocator<Pair>, OrphanRuleMarker, _>(
        (*queue).as_mut(),
        (
            <RvalueRef<i32>>::bind(&mut (6)),
            <RvalueRef<i32>>::bind(&mut (7)),
        ),
    );
    deque_emplace_back::<Pair, CxxAllocator<Pair>, OrphanRuleMarker, _>((*queue).as_mut(), ());
}
pub unsafe fn emplace_scalar_9(mut values: *mut CxxVector<i64>, mut x: i32) {
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>((values).bind_lvalue(), ());
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (values).bind_lvalue(),
        (<LvalueRef<i32>>::bind(&mut x),),
    );
}
pub unsafe fn emplace_ref_through_ptr_10(mut pairs: *mut CxxVector<Pair>) {
    let p: *mut Pair = &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (pairs).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (1)),
            <RvalueRef<i32>>::bind(&mut (2)),
        ),
    );
    (*p).second = 3;
    (*CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (pairs).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (4)),),
    ))
    .second += 1;
}
pub unsafe fn emplace_addr_11(values: LvalueRef<CxxVector<i32>>) -> *mut i32 {
    let values = (values.as_ptr() as *mut CxxVector<i32>);
    return (&mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (values).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (9)),),
    ));
}
pub unsafe fn emplace_self_reads_12(
    mut values: *mut CxxVector<i64>,
    mut pairs: *mut CxxVector<Pair>,
) {
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (values).bind_lvalue(),
        (<RvalueRef<u64>>::bind(
            &mut ((CxxVector::size(((values).cast_const()).bind_lvalue_const())) as u64),
        ),),
    );
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (pairs).bind_lvalue(),
        (<LvalueRef<Pair>>::bind(
            &mut (*CxxVector::element((pairs).bind_lvalue(), (0_usize))),
        ),),
    );
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (pairs).bind_lvalue(),
        (
            <LvalueRef<i32>>::bind(&mut (*CxxVector::back((pairs).bind_lvalue())).first),
            <RvalueRef<i32>>::bind(
                &mut ((CxxVector::size(((pairs).cast_const()).bind_lvalue_const())) as i32),
            ),
        ),
    );
}
pub unsafe fn emplace_ref_self_read_13(values: LvalueRef<CxxVector<i64>>) -> LvalueRef<i64> {
    let values = (values.as_ptr() as *mut CxxVector<i64>);
    return LvalueRef::bind(&mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (values).bind_lvalue(),
        (<LvalueRef<i64>>::bind(&mut *CxxVector::front(
            (values).bind_lvalue(),
        )),),
    ));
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
    let mut p: *mut u8 =
        CxxVector::data((&mut *CxxVector::element((v).bind_lvalue(), (0_usize))).bind_lvalue());
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (v).bind_lvalue(),
        (
            <LvalueRef<*mut u8>>::bind(&mut p),
            <RvalueRef<*mut u8>>::bind(&mut (p.offset((3) as isize))),
        ),
    );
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
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (v).bind_lvalue(),
        (<LvalueRef<Plain>>::bind(&mut p),),
    );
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
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (v).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (1)),),
    );
}
pub unsafe fn emplace_from_sibling_18(mut s: *mut Bytes) {
    let mut p: *mut u8 = (*s).b.as_mut_ptr();
    let mut v: *mut CxxVector<CxxVector<u8>> = (&mut (*s).v as *mut CxxVector<CxxVector<u8>>);
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (v).bind_lvalue(),
        (
            <LvalueRef<*mut u8>>::bind(&mut p),
            <RvalueRef<*mut u8>>::bind(&mut (p.offset((3) as isize))),
        ),
    );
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
                temporary!(__tmp_4: *mut Chunk = ZeroInitialization::zero_init());
                CxxVector::push_back_rvalue(
                    (dest).bind_lvalue(),
                    (temporary!(__tmp_4 = (chunk))).bind_rvalue(),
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
            (&mut *CxxVector::element((&mut vecs).bind_lvalue(), (0_usize))).bind_lvalue_const()
        ))
    );
    object!(jpg, JPEGData::constructor_1());
    push_local_from_field_1((&mut jpg as *mut JPEGData), true);
    assert!(((CxxVector::size((&mut jpg.com_data).bind_lvalue_const())) == (1_usize)));
    assert!(
        ((CxxVector::size(
            (&mut *CxxVector::element((&mut jpg.com_data).bind_lvalue(), (0_usize)))
                .bind_lvalue_const()
        )) == (3_usize))
    );
    assert!(
        (((*CxxVector::element(
            (&mut *CxxVector::element((&mut jpg.com_data).bind_lvalue(), (0_usize))).bind_lvalue(),
            (0_usize)
        )) as i32)
            == (1))
    );
    assert!(
        (((*CxxVector::element(
            (&mut *CxxVector::element((&mut jpg.com_data).bind_lvalue(), (0_usize))).bind_lvalue(),
            (1_usize)
        )) as i32)
            == (2))
    );
    assert!(
        (((*CxxVector::element(
            (&mut *CxxVector::element((&mut jpg.com_data).bind_lvalue(), (0_usize))).bind_lvalue(),
            (2_usize)
        )) as i32)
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
    assert!((((*CxxVector::element((&mut chunks).bind_lvalue(), (0_usize))).data) == (42)));
    emplace_local_from_field_4((&mut jpg as *mut JPEGData), false);
    assert!(((CxxVector::size((&mut jpg.app_data).bind_lvalue_const())) == (1_usize)));
    assert!(
        ((CxxVector::size(
            (&mut *CxxVector::element((&mut jpg.app_data).bind_lvalue(), (0_usize)))
                .bind_lvalue_const()
        )) == (3_usize))
    );
    assert!(
        (((*CxxVector::element(
            (&mut *CxxVector::element((&mut jpg.app_data).bind_lvalue(), (0_usize))).bind_lvalue(),
            (0_usize)
        )) as i32)
            == (1))
    );
    assert!(
        (((*CxxVector::element(
            (&mut *CxxVector::element((&mut jpg.app_data).bind_lvalue(), (0_usize))).bind_lvalue(),
            (2_usize)
        )) as i32)
            == (3))
    );
    assert!(((CxxVector::size((&mut jpg.com_data).bind_lvalue_const())) == (1_usize)));
    w.chunk.data = 99;
    w.output = (&mut chunks as *mut CxxVector<Chunk>);
    nested_emplace_move_5((&mut w as *mut Writer));
    assert!(((CxxVector::size((&mut chunks).bind_lvalue_const())) == (2_usize)));
    assert!((((*CxxVector::element((&mut chunks).bind_lvalue(), (1_usize))).data) == (99)));
    self_ref_push_6((&mut chunks as *mut CxxVector<Chunk>));
    assert!(((CxxVector::size((&mut chunks).bind_lvalue_const())) == (3_usize)));
    assert!((((*CxxVector::element((&mut chunks).bind_lvalue(), (2_usize))).data) == (42)));
    object!(reserved, (CxxVector<Chunk>), |reserved| {
        Constructor::construct((reserved), ())
    });
    CxxVector::reserve((&mut reserved).bind_lvalue(), (2_usize));
    CxxVector::push_back(
        (&mut reserved).bind_lvalue(),
        (&mut *CxxVector::element((&mut chunks).bind_lvalue(), (1_usize))).bind_lvalue_const(),
    );
    self_ref_push_6((&mut reserved as *mut CxxVector<Chunk>));
    assert!(((CxxVector::size((&mut reserved).bind_lvalue_const())) == (2_usize)));
    assert!(
        ((((*CxxVector::element((&mut reserved).bind_lvalue(), (0_usize))).data) == (99))
            && (((*CxxVector::element((&mut reserved).bind_lvalue(), (1_usize))).data) == (99)))
    );
    object!(pairs, (CxxVector<Pair>), |pairs| Constructor::construct(
        (pairs),
        ()
    ));
    emplace_ctor_args_7((&mut pairs as *mut CxxVector<Pair>));
    assert!(((CxxVector::size((&mut pairs).bind_lvalue_const())) == (3_usize)));
    assert!(
        ((((*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).first) == (-1_i32))
            && (((*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).second) == (-1_i32)))
    );
    assert!(
        ((((*CxxVector::element((&mut pairs).bind_lvalue(), (1_usize))).first) == (3))
            && (((*CxxVector::element((&mut pairs).bind_lvalue(), (1_usize))).second) == (0)))
    );
    assert!(
        ((((*CxxVector::element((&mut pairs).bind_lvalue(), (2_usize))).first) == (4))
            && (((*CxxVector::element((&mut pairs).bind_lvalue(), (2_usize))).second) == (10)))
    );
    let mut queue: Vec<Pair> = Vec::new();
    let _dtor_queue = std::mem::DropGuard::new(&raw mut queue, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    emplace_deque_8((&mut queue as *mut Vec<Pair>));
    assert!((((((queue)[0]).first) == (6)) && ((((queue)[0]).second) == (14))));
    assert!(
        ((((*{
            let __n = (queue).len() - 1;
            &mut (queue)[__n]
        })
        .first)
            == (-1_i32))
            && (((*{
                let __n = (queue).len() - 1;
                &mut (queue)[__n]
            })
            .second)
                == (-1_i32)))
    );
    object!(values, (CxxVector<i64>), |values| Constructor::construct(
        (values),
        ()
    ));
    emplace_scalar_9((&mut values as *mut CxxVector<i64>), 7);
    assert!(((CxxVector::size((&mut values).bind_lvalue_const())) == (2_usize)));
    assert!(((*CxxVector::element((&mut values).bind_lvalue(), (0_usize))) == (0_i64)));
    assert!(((*CxxVector::element((&mut values).bind_lvalue(), (1_usize))) == (7_i64)));
    object!(ints, (CxxVector<i32>), |ints| Constructor::construct(
        (ints),
        ()
    ));
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (&mut ints).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (0)),),
    );
    let r: *mut i32 = &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (&mut ints).bind_lvalue(),
        (<RvalueRef<i32>>::bind(&mut (1)),),
    );
    (*r) = 5;
    let mut q: *mut i32 = emplace_addr_11(LvalueRef::bind(&mut ints));
    (*q) += 1;
    assert!(
        ((((CxxVector::size((&mut ints).bind_lvalue_const())) == (3_usize))
            && ((*CxxVector::element((&mut ints).bind_lvalue(), (1_usize))) == (5)))
            && ((*CxxVector::element((&mut ints).bind_lvalue(), (2_usize))) == (10)))
    );
    let mut ints_queue: Vec<i32> = Vec::new();
    let _dtor_ints_queue = std::mem::DropGuard::new(&raw mut ints_queue, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*deque_emplace_back::<i32, CxxAllocator<i32>, OrphanRuleMarker, _>(
        (ints_queue).as_mut(),
        (<RvalueRef<i32>>::bind(&mut (2)),),
    )) += 3;
    assert!((((ints_queue)[0]) == (5)));
    object!(more_pairs, (CxxVector<Pair>), |more_pairs| {
        Constructor::construct((more_pairs), ())
    });
    emplace_ref_through_ptr_10((&mut more_pairs as *mut CxxVector<Pair>));
    assert!(
        ((((*CxxVector::element((&mut more_pairs).bind_lvalue(), (0_usize))).first) == (1))
            && (((*CxxVector::element((&mut more_pairs).bind_lvalue(), (0_usize))).second) == (3)))
    );
    assert!(
        ((((*CxxVector::element((&mut more_pairs).bind_lvalue(), (1_usize))).first) == (4))
            && (((*CxxVector::element((&mut more_pairs).bind_lvalue(), (1_usize))).second) == (1)))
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
    &mut *CxxVector::emplace_back::<OrphanRuleMarker, _>(
        (&mut self_pairs).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (1)),
            <RvalueRef<i32>>::bind(&mut (2)),
        ),
    );
    emplace_self_reads_12(
        (&mut self_values as *mut CxxVector<i64>),
        (&mut self_pairs as *mut CxxVector<Pair>),
    );
    (*((emplace_ref_self_read_13(LvalueRef::bind(&mut self_values))).as_ptr() as *mut i64)) +=
        1_i64;
    assert!(
        ((((CxxVector::size((&mut self_values).bind_lvalue_const())) == (3_usize))
            && ((*CxxVector::element((&mut self_values).bind_lvalue(), (1_usize))) == (1_i64)))
            && ((*CxxVector::element((&mut self_values).bind_lvalue(), (2_usize))) == (8_i64)))
    );
    assert!(
        ((((*CxxVector::element((&mut self_pairs).bind_lvalue(), (1_usize))).first) == (1))
            && (((*CxxVector::element((&mut self_pairs).bind_lvalue(), (1_usize))).second) == (4)))
    );
    assert!(
        ((((*CxxVector::element((&mut self_pairs).bind_lvalue(), (2_usize))).first) == (1))
            && (((*CxxVector::element((&mut self_pairs).bind_lvalue(), (2_usize))).second) == (4)))
    );
    object!(rows, (CxxVector<CxxVector<u8>>), |rows| {
        temporary!(__tmp_5: [ CxxVector<u8> ; 1] = ZeroInitialization::zero_init());
        Constructor::construct(
            (rows),
            ((&mut (CxxInitializerList::new(
                (temporary!(__tmp_5, {
                    Constructor::construct(
                        (&raw mut (*&raw mut __tmp_5)[0]),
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
            && (((*CxxVector::element(
                (&mut *CxxVector::element((&mut rows).bind_lvalue(), (1_usize))).bind_lvalue(),
                (2_usize)
            )) as i32)
                == (3)))
    );
    object!(bytes, (Bytes), |bytes| {
        Constructor::construct((&raw mut (*bytes).v), ());
        (&raw mut (*bytes).b).write([4_u8, 5_u8, 6_u8]);
    });
    emplace_from_sibling_18((&mut bytes as *mut Bytes));
    assert!(
        (((CxxVector::size((&mut bytes.v).bind_lvalue_const())) == (1_usize))
            && (((*CxxVector::element(
                (&mut *CxxVector::element((&mut bytes.v).bind_lvalue(), (0_usize))).bind_lvalue(),
                (2_usize)
            )) as i32)
                == (6)))
    );
    object!(plains, (CxxVector<Plain>), |plains| Constructor::construct(
        (plains),
        ()
    ));
    emplace_plain_15((&mut plains as *mut CxxVector<Plain>));
    assert!(
        ((((*CxxVector::element((&mut plains).bind_lvalue(), (0_usize))).a) == (1))
            && (((*CxxVector::element((&mut plains).bind_lvalue(), (0_usize))).b[(1) as usize])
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
        ((((*CxxVector::element((&mut counted).bind_lvalue(), (0_usize))).seen) == (0_usize))
            && (((*CxxVector::element((&mut counted).bind_lvalue(), (1_usize))).seen)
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
            && ((*CxxVector::element((&mut pointers).bind_lvalue(), (0_usize)))
                == (&mut (*CxxVector::element((&mut chunks).bind_lvalue(), (0_usize)))
                    as *mut Chunk)))
            && ((*CxxVector::element((&mut pointers).bind_lvalue(), (2_usize)))
                == (&mut (*CxxVector::element((&mut chunks).bind_lvalue(), (2_usize)))
                    as *mut Chunk)))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (*mut [u8; 3], RvalueRef<*mut u8>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: *mut CxxVector<u8>,
        __args: (*mut [u8; 3], RvalueRef<*mut u8>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<CxxVector<u8>>);
        let args_3 = (args_3.as_ptr() as *mut *mut u8);
        &({
            let __p: *mut CxxVector<u8> = (p as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_6: *mut u8 = ZeroInitialization::zero_init());
                temporary!(__tmp_7: *mut u8 = ZeroInitialization::zero_init());
                {
                    Constructor::construct((__p), ());
                    let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end((__p).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (__p).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_6 = (*args_2).as_mut_ptr())).bind_parameter_object(),
                        (temporary!(__tmp_7 = (*args_3))).bind_parameter_object(),
                    );
                }
            };
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Self>,), OrphanRuleMarker> for Chunk {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (), OrphanRuleMarker> for Pair {
    unsafe fn emplace_construct(a: LvalueRef<CxxAllocator<Self>>, p: *mut Self, __args: ()) {
        let () = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write(<Self>::default());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for Pair {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Pair::constructor_2(__p, (*args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Pair
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Pair::constructor_3(__p, (*args_2), (*args_3));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<i64>, (), OrphanRuleMarker> for i64 {
    unsafe fn emplace_construct(a: LvalueRef<CxxAllocator<i64>>, p: *mut i64, __args: ()) {
        let () = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<i64>);
        &({
            let __p: *mut i64 = (p as *mut ::libc::c_void).cast();
            (__p).write(0_i64);
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<i64>, (LvalueRef<i32>,), OrphanRuleMarker> for i64 {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<i64>>,
        p: *mut i64,
        __args: (LvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<i64>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut i64 = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args) as i64));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<i32>, (RvalueRef<i32>,), OrphanRuleMarker> for i32 {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<i32>>,
        p: *mut i32,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<i32>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut i32 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<i64>, (RvalueRef<u64>,), OrphanRuleMarker> for i64 {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<i64>>,
        p: *mut i64,
        __args: (RvalueRef<u64>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<i64>);
        let args = (args.as_ptr() as *mut u64);
        &({
            let __p: *mut i64 = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args) as i64));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<Self>,), OrphanRuleMarker> for Pair {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Pair
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Pair::constructor_3(__p, (*args_2), (*args_3));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<i64>, (LvalueRef<i64>,), OrphanRuleMarker> for i64 {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<i64>>,
        p: *mut i64,
        __args: (LvalueRef<i64>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<i64>);
        let args = (args.as_ptr() as *mut i64);
        &({
            let __p: *mut i64 = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (LvalueRef<*mut u8>, RvalueRef<*mut u8>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: *mut CxxVector<u8>,
        __args: (LvalueRef<*mut u8>, RvalueRef<*mut u8>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<CxxVector<u8>>);
        let args_2 = (args_2.as_ptr() as *mut *mut u8);
        let args_3 = (args_3.as_ptr() as *mut *mut u8);
        &({
            let __p: *mut CxxVector<u8> = (p as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_8: *mut u8 = ZeroInitialization::zero_init());
                temporary!(__tmp_9: *mut u8 = ZeroInitialization::zero_init());
                {
                    Constructor::construct((__p), ());
                    let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end((__p).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (__p).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_8 = (*args_2))).bind_parameter_object(),
                        (temporary!(__tmp_9 = (*args_3))).bind_parameter_object(),
                    );
                }
            };
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<Self>,), OrphanRuleMarker> for Plain {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            (__p).write((*args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Counted
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Counted::constructor_1(__p, (*args));
            __p
        });
    }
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

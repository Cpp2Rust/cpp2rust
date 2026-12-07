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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Chunk {
    pub data: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Writer {
    pub output: *mut UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>,
    pub chunk: Chunk,
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct JPEGData {
    pub com_data: UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    >,
    pub app_data: UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    >,
}
impl JPEGData {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for JPEGData {
    fn default() -> Self {
        unsafe {
            JPEGData {
                com_data: {
                    let mut __v: UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    > = ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
                app_data: {
                    let mut __v: UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    > = ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
pub unsafe fn push_param_0(
    mut dest: *mut UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    >,
) {
    UnsafeCxxVector::push_back_rvalue(
        (dest).bind::<LvalueRef<
            UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            >,
        >>(),
        (&mut {
            {
                let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
                    ZeroInitialization::zero_init();
                DefaultConstructible::default_constructor(&raw mut __v);
                __v
            }
        })
            .bind::<RvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
    );
}
pub unsafe fn push_local_from_field_1(mut jpg: *mut JPEGData, mut cond: bool) {
    let mut head: [u8; 3] = [1_u8, 2_u8, 3_u8];
    let mut dest: *mut UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    > = std::ptr::null_mut();
    if cond {
        dest = (&mut (*jpg).com_data
            as *mut UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            >);
    } else {
        dest = (&mut (*jpg).app_data
            as *mut UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            >);
    }
    UnsafeCxxVector::push_back_rvalue(
        (dest).bind::<LvalueRef<
            UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            >,
        >>(),
        (&mut {
            {
                let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
                    ZeroInitialization::zero_init();
                Constructor::constructor(&raw mut __v, ());
                UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::insert_iterators(
                    LvalueRef::bind(&raw mut __v),
                    UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::end(LvalueRef::bind(
                        &raw mut __v,
                    )),
                    head.as_mut_ptr(),
                    head.as_mut_ptr().offset((3) as isize),
                );
                __v
            }
        })
            .bind::<RvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
    );
}
pub unsafe fn shrink_through_ptr_2(
    mut comps: *mut UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>,
) {
    UnsafeCxxVector::shrink_to_fit(
        (comps).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
    );
}
pub unsafe fn nested_push_move_3(mut bw: *mut Writer) {
    UnsafeCxxVector::push_back_rvalue(
        ((*bw).output).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
        (&mut (*bw).chunk).bind::<RvalueRef<Chunk>>(),
    );
}
pub unsafe fn emplace_local_from_field_4(mut jpg: *mut JPEGData, mut cond: bool) {
    let mut head: [u8; 3] = [1_u8, 2_u8, 3_u8];
    let mut dest: *mut UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    > = std::ptr::null_mut();
    if cond {
        dest = (&mut (*jpg).com_data
            as *mut UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            >);
    } else {
        dest = (&mut (*jpg).app_data
            as *mut UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            >);
    }
    {
        let mut __init: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> = {
            let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(&raw mut __v, ());
            UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::insert_iterators(
                LvalueRef::bind(&raw mut __v),
                UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::end(LvalueRef::bind(
                    &raw mut __v,
                )),
                head.as_mut_ptr(),
                head.as_mut_ptr().offset((3) as isize),
            );
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (dest).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >>(),
            (RvalueRef::<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
pub unsafe fn nested_emplace_move_5(mut bw: *mut Writer) {
    {
        let mut __init: Chunk = (*bw).chunk;
        let __elem = UnsafeCxxVector::emplace_back(
            ((*bw).output)
                .bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
            (RvalueRef::<Chunk>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
pub unsafe fn self_ref_push_6(
    mut comps: *mut UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>,
) {
    UnsafeCxxVector::push_back(
        (comps).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
        (&mut *UnsafeCxxVector::front(
            (comps).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
        ))
            .bind::<LvalueRef<Const<Chunk>>>(),
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, i32, i32)]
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
pub unsafe fn emplace_ctor_args_7(
    mut pairs: *mut UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>,
) {
    {
        let mut __init: Pair = <Pair>::default();
        let __elem = UnsafeCxxVector::emplace_back(
            (pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_2(&raw mut __v, 3);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(&raw mut __v, 4, 5);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
pub unsafe fn emplace_deque_8(mut queue: *mut Vec<Pair>) {
    (*queue).push_mut({
        let mut __v: Pair = ZeroInitialization::zero_init();
        Pair::constructor_3(&raw mut __v, 6, 7);
        __v
    });
    (*queue).push_mut(<Pair>::default());
}
pub unsafe fn emplace_scalar_9(
    mut values: *mut UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>,
    mut x: i32,
) {
    {
        let mut __init: i64 = 0_i64;
        let __elem = UnsafeCxxVector::emplace_back(
            (values).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
            (RvalueRef::<i64>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: i64 = (x as i64);
        let __elem = UnsafeCxxVector::emplace_back(
            (values).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
            (RvalueRef::<i64>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
pub unsafe fn emplace_ref_through_ptr_10(
    mut pairs: *mut UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>,
) {
    let p: *mut Pair = {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(&raw mut __v, 1, 2);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    (*p).second = 3;
    (*{
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_2(&raw mut __v, 4);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    })
    .second += 1;
}
pub unsafe fn emplace_addr_11(
    values: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
) -> *mut i32 {
    return ({
        let mut __init: i32 = 9;
        let __elem = UnsafeCxxVector::emplace_back(
            (values).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            (RvalueRef::<i32>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    });
}
pub unsafe fn emplace_self_reads_12(
    mut values: *mut UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>,
    mut pairs: *mut UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>,
) {
    {
        let mut __init: i64 = ((UnsafeCxxVector::size(
            ((values).cast_const())
                .bind::<LvalueRef<Const<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>>(),
        )) as i64);
        let __elem = UnsafeCxxVector::emplace_back(
            (values).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
            (RvalueRef::<i64>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Pair = (*UnsafeCxxVector::element(
            (pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            0_usize,
        ));
        let __elem = UnsafeCxxVector::emplace_back(
            (pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(&raw mut __v, (*UnsafeCxxVector::back((pairs ).bind::<LvalueRef<UnsafeCxxVector<Pair , UnsafeCxxStdAllocator<Pair > >>>())) . first , ( ( UnsafeCxxVector::size((( pairs ) .cast_const() ).bind::<LvalueRef<Const<UnsafeCxxVector<Pair , UnsafeCxxStdAllocator<Pair > >>>>()) ) as i32 ) ) ;
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
pub unsafe fn emplace_ref_self_read_13(
    values: *mut UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>,
) -> *mut i64 {
    return {
        let mut __init: i64 = (*UnsafeCxxVector::front(
            (values).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
        ));
        let __elem = UnsafeCxxVector::emplace_back(
            (values).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
            (RvalueRef::<i64>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Bytes {
    pub v: UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    >,
    pub b: [u8; 3],
}
impl Bytes {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Bytes {
    fn default() -> Self {
        unsafe {
            Bytes {
                v: {
                    let mut __v: UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    > = ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
                b: [0_u8; 3],
            }
        }
    }
}
pub unsafe fn emplace_from_element_14(
    mut v: *mut UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    >,
) {
    let mut p: *mut u8 = UnsafeCxxVector::data(
        (&mut *UnsafeCxxVector::element(
            (v).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >>(),
            0_usize,
        ))
            .bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
    );
    {
        let mut __init: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> = {
            let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(&raw mut __v, ());
            UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::insert_iterators(
                LvalueRef::bind(&raw mut __v),
                UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::end(LvalueRef::bind(
                    &raw mut __v,
                )),
                p,
                p.offset((3) as isize),
            );
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (v).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >>(),
            (RvalueRef::<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Plain {
    pub a: i32,
    pub b: [f64; 2],
}
pub unsafe fn emplace_plain_15(mut v: *mut UnsafeCxxVector<Plain, UnsafeCxxStdAllocator<Plain>>) {
    let mut p: Plain = Plain {
        a: 1,
        b: [2_f64, 3_f64],
    };
    {
        let mut __init: Plain = p;
        let __elem = UnsafeCxxVector::emplace_back(
            (v).bind::<LvalueRef<UnsafeCxxVector<Plain, UnsafeCxxStdAllocator<Plain>>>>(),
            (RvalueRef::<Plain>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
pub static mut all_counted_16: std::cell::LazyCell<
    *mut UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>,
> = std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, explicit, i32)]
pub struct Counted {
    pub seen: usize,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).seen).write(UnsafeCxxVector::size((( (*std::cell::LazyCell::force_mut(&mut *&raw mut all_counted_16)) ) .cast_const() ).bind::<LvalueRef<Const<UnsafeCxxVector<Counted , UnsafeCxxStdAllocator<Counted > >>>>()) );
    }
}
impl Counted {}
pub unsafe fn emplace_counted_17(
    mut v: *mut UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>,
) {
    {
        let mut __init: Counted = {
            let mut __v: Counted = ZeroInitialization::zero_init();
            Counted::constructor_1(&raw mut __v, 1);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (v).bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
            (RvalueRef::<Counted>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
pub unsafe fn emplace_from_sibling_18(mut s: *mut Bytes) {
    let mut p: *mut u8 = (*s).b.as_mut_ptr();
    let mut v: *mut UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    > = (&mut (*s).v
        as *mut UnsafeCxxVector<
            UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
        >);
    {
        let mut __init: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> = {
            let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(&raw mut __v, ());
            UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::insert_iterators(
                LvalueRef::bind(&raw mut __v),
                UnsafeCxxVector::<u8, UnsafeCxxStdAllocator<u8>>::end(LvalueRef::bind(
                    &raw mut __v,
                )),
                p,
                p.offset((3) as isize),
            );
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (v).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >>(),
            (RvalueRef::<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
}
pub unsafe fn push_addresses_19(
    mut dest: *mut UnsafeCxxVector<*mut Chunk, UnsafeCxxStdAllocator<*mut Chunk>>,
    chunks: *mut UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>,
) {
    'loop_: for chunk in IterRange::new(
        UnsafeCxxVector::begin(
            (chunks).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
        ),
        UnsafeCxxVector::end(
            (chunks).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
        ),
    ) {
        let chunk: *mut Chunk = &mut (*chunk.iter_deref());
        UnsafeCxxVector::push_back_rvalue(
            (dest)
                .bind::<LvalueRef<UnsafeCxxVector<*mut Chunk, UnsafeCxxStdAllocator<*mut Chunk>>>>(
                ),
            (&mut { (chunk) }).bind::<RvalueRef<*mut Chunk>>(),
        );
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut vecs: UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    > = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
        > = ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    push_param_0(
        (&mut vecs
            as *mut UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            >),
    );
    assert!(
        ((UnsafeCxxVector::size((&mut vecs).bind::<LvalueRef<
            Const<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >,
        >>()))
            == (1_usize))
    );
    assert!(UnsafeCxxVector::empty(
        (&mut *UnsafeCxxVector::element(
            (&mut vecs).bind::<LvalueRef<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >>(),
            0_usize
        ))
            .bind::<LvalueRef<Const<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>>()
    ));
    let mut jpg: JPEGData = <JPEGData>::default();
    push_local_from_field_1((&mut jpg as *mut JPEGData), true);
    assert!(
        ((UnsafeCxxVector::size((&mut jpg.com_data).bind::<LvalueRef<
            Const<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >,
        >>()))
            == (1_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut *UnsafeCxxVector::element(
                (&mut jpg.com_data).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<Const<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>>()
        )) == (3_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut jpg.com_data).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
            0_usize
        )) as i32)
            == (1))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut jpg.com_data).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
            1_usize
        )) as i32)
            == (2))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut jpg.com_data).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
            2_usize
        )) as i32)
            == (3))
    );
    assert!(UnsafeCxxVector::empty(
        (&mut jpg.app_data).bind::<LvalueRef<
            Const<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >,
        >>()
    ));
    let mut chunks: UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>> = {
        let mut __v: UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    shrink_through_ptr_2(
        (&mut chunks as *mut UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>),
    );
    assert!(UnsafeCxxVector::empty((&mut chunks).bind::<LvalueRef<
        Const<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>,
    >>()));
    let mut w: Writer = <Writer>::default();
    w.chunk.data = 42;
    w.output = (&mut chunks as *mut UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>);
    nested_push_move_3((&mut w as *mut Writer));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut chunks)
                .bind::<LvalueRef<Const<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>>()
        )) == (1_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut chunks).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
            0_usize
        ))
        .data)
            == (42))
    );
    emplace_local_from_field_4((&mut jpg as *mut JPEGData), false);
    assert!(
        ((UnsafeCxxVector::size((&mut jpg.app_data).bind::<LvalueRef<
            Const<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >,
        >>()))
            == (1_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut *UnsafeCxxVector::element(
                (&mut jpg.app_data).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<Const<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>>()
        )) == (3_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut jpg.app_data).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
            0_usize
        )) as i32)
            == (1))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut *UnsafeCxxVector::element(
                (&mut jpg.app_data).bind::<LvalueRef<
                    UnsafeCxxVector<
                        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                    >,
                >>(),
                0_usize
            ))
                .bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
            2_usize
        )) as i32)
            == (3))
    );
    assert!(
        ((UnsafeCxxVector::size((&mut jpg.com_data).bind::<LvalueRef<
            Const<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >,
        >>()))
            == (1_usize))
    );
    w.chunk.data = 99;
    w.output = (&mut chunks as *mut UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>);
    nested_emplace_move_5((&mut w as *mut Writer));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut chunks)
                .bind::<LvalueRef<Const<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>>()
        )) == (2_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut chunks).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
            1_usize
        ))
        .data)
            == (99))
    );
    self_ref_push_6((&mut chunks as *mut UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut chunks)
                .bind::<LvalueRef<Const<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>>()
        )) == (3_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut chunks).bind::<LvalueRef<UnsafeCxxVector<Chunk, UnsafeCxxStdAllocator<Chunk>>>>(),
            2_usize
        ))
        .data)
            == (42))
    );
    let mut pairs: UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>> = {
        let mut __v: UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    emplace_ctor_args_7((&mut pairs as *mut UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>));
    assert!(
        ((UnsafeCxxVector::size(
            (&mut pairs)
                .bind::<LvalueRef<Const<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>>()
        )) == (3_usize))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            0_usize
        ))
        .first)
            == (-1_i32))
            && (((*UnsafeCxxVector::element(
                (&mut pairs)
                    .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
                0_usize
            ))
            .second)
                == (-1_i32))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            1_usize
        ))
        .first)
            == (3))
            && (((*UnsafeCxxVector::element(
                (&mut pairs)
                    .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
                1_usize
            ))
            .second)
                == (0))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut pairs).bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            2_usize
        ))
        .first)
            == (4))
            && (((*UnsafeCxxVector::element(
                (&mut pairs)
                    .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
                2_usize
            ))
            .second)
                == (10))
    );
    let mut queue: Vec<Pair> = Vec::new();
    emplace_deque_8((&mut queue as *mut Vec<Pair>));
    assert!((((queue[0]).first) == (6)) && (((queue[0]).second) == (14)));
    assert!(
        (((*{
            let __n = queue.len() - 1;
            &mut queue[__n]
        })
        .first)
            == (-1_i32))
            && (((*{
                let __n = queue.len() - 1;
                &mut queue[__n]
            })
            .second)
                == (-1_i32))
    );
    let mut values: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> = {
        let mut __v: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    emplace_scalar_9(
        (&mut values as *mut UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>),
        7,
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut values)
                .bind::<LvalueRef<Const<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>>()
        )) == (2_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut values).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
            0_usize
        )) == (0_i64))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut values).bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
            1_usize
        )) == (7_i64))
    );
    let mut ints: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut __init: i32 = 0;
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut ints).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            (RvalueRef::<i32>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    let r: *mut i32 = {
        let mut __init: i32 = 1;
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut ints).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
            (RvalueRef::<i32>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    (*r) = 5;
    let mut q: *mut i32 = emplace_addr_11(&mut ints);
    (*q) += 1;
    assert!(
        (((UnsafeCxxVector::size(
            (&mut ints)
                .bind::<LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>>()
        )) == (3_usize))
            && ((*UnsafeCxxVector::element(
                (&mut ints).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                1_usize
            )) == (5)))
            && ((*UnsafeCxxVector::element(
                (&mut ints).bind::<LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>(),
                2_usize
            )) == (10))
    );
    let mut ints_queue: Vec<i32> = Vec::new();
    (*ints_queue.push_mut(2)) += 3;
    assert!(((ints_queue[0]) == (5)));
    let mut more_pairs: UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>> = {
        let mut __v: UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    emplace_ref_through_ptr_10(
        (&mut more_pairs as *mut UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>),
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut more_pairs)
                .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            0_usize
        ))
        .first)
            == (1))
            && (((*UnsafeCxxVector::element(
                (&mut more_pairs)
                    .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
                0_usize
            ))
            .second)
                == (3))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut more_pairs)
                .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            1_usize
        ))
        .first)
            == (4))
            && (((*UnsafeCxxVector::element(
                (&mut more_pairs)
                    .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
                1_usize
            ))
            .second)
                == (1))
    );
    let mut self_values: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> = {
        let mut __v: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut { UnsafeCxxInitializerList::new([7_i64]) })
                .bind::<ParameterObject<UnsafeCxxInitializerList<i64>>>(),),
        );
        __v
    };
    let mut self_pairs: UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>> = {
        let mut __v: UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    {
        let mut __init: Pair = {
            let mut __v: Pair = ZeroInitialization::zero_init();
            Pair::constructor_3(&raw mut __v, 1, 2);
            __v
        };
        let __elem = UnsafeCxxVector::emplace_back(
            (&mut self_pairs)
                .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            (RvalueRef::<Pair>::bind(&raw mut __init),),
        );
        Destructible::destroy(&raw mut __init);
        &mut *__elem
    };
    emplace_self_reads_12(
        (&mut self_values as *mut UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>),
        (&mut self_pairs as *mut UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>),
    );
    (*emplace_ref_self_read_13(&mut self_values)) += 1_i64;
    assert!(
        (((UnsafeCxxVector::size(
            (&mut self_values)
                .bind::<LvalueRef<Const<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>>()
        )) == (3_usize))
            && ((*UnsafeCxxVector::element(
                (&mut self_values)
                    .bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
                1_usize
            )) == (1_i64)))
            && ((*UnsafeCxxVector::element(
                (&mut self_values)
                    .bind::<LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>(),
                2_usize
            )) == (8_i64))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut self_pairs)
                .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            1_usize
        ))
        .first)
            == (1))
            && (((*UnsafeCxxVector::element(
                (&mut self_pairs)
                    .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
                1_usize
            ))
            .second)
                == (4))
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut self_pairs)
                .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
            2_usize
        ))
        .first)
            == (1))
            && (((*UnsafeCxxVector::element(
                (&mut self_pairs)
                    .bind::<LvalueRef<UnsafeCxxVector<Pair, UnsafeCxxStdAllocator<Pair>>>>(),
                2_usize
            ))
            .second)
                == (4))
    );
    let mut rows: UnsafeCxxVector<
        UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
        UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
    > = {
        let mut __v: UnsafeCxxVector<
            UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
            UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
        > = ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            ((&mut {
                UnsafeCxxInitializerList::new([{
                    let mut __v: UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>> =
                        ZeroInitialization::zero_init();
                    Constructor::constructor(
                        &raw mut __v,
                        ((&mut { UnsafeCxxInitializerList::new([1_u8, 2_u8, 3_u8]) })
                            .bind::<ParameterObject<UnsafeCxxInitializerList<u8>>>(),),
                    );
                    __v
                }])
            })
                .bind::<ParameterObject<
                    UnsafeCxxInitializerList<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >>(),),
        );
        __v
    };
    emplace_from_element_14(
        (&mut rows
            as *mut UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            >),
    );
    assert!(
        ((UnsafeCxxVector::size((&mut rows).bind::<LvalueRef<
            Const<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >,
        >>()))
            == (2_usize))
            && (((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element(
                    (&mut rows).bind::<LvalueRef<
                        UnsafeCxxVector<
                            UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                            UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                        >,
                    >>(),
                    1_usize
                ))
                    .bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
                2_usize
            )) as i32)
                == (3))
    );
    let mut bytes: Bytes = Bytes {
        v: {
            let mut __v: UnsafeCxxVector<
                UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
            > = ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        },
        b: [4_u8, 5_u8, 6_u8],
    };
    emplace_from_sibling_18((&mut bytes as *mut Bytes));
    assert!(
        ((UnsafeCxxVector::size((&mut bytes.v).bind::<LvalueRef<
            Const<
                UnsafeCxxVector<
                    UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                    UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                >,
            >,
        >>()))
            == (1_usize))
            && (((*UnsafeCxxVector::element(
                (&mut *UnsafeCxxVector::element(
                    (&mut bytes.v).bind::<LvalueRef<
                        UnsafeCxxVector<
                            UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>,
                            UnsafeCxxStdAllocator<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>,
                        >,
                    >>(),
                    0_usize
                ))
                    .bind::<LvalueRef<UnsafeCxxVector<u8, UnsafeCxxStdAllocator<u8>>>>(),
                2_usize
            )) as i32)
                == (6))
    );
    let mut plains: UnsafeCxxVector<Plain, UnsafeCxxStdAllocator<Plain>> = {
        let mut __v: UnsafeCxxVector<Plain, UnsafeCxxStdAllocator<Plain>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    emplace_plain_15((&mut plains as *mut UnsafeCxxVector<Plain, UnsafeCxxStdAllocator<Plain>>));
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut plains).bind::<LvalueRef<UnsafeCxxVector<Plain, UnsafeCxxStdAllocator<Plain>>>>(),
            0_usize
        ))
        .a) == (1))
            && (((*UnsafeCxxVector::element(
                (&mut plains)
                    .bind::<LvalueRef<UnsafeCxxVector<Plain, UnsafeCxxStdAllocator<Plain>>>>(),
                0_usize
            ))
            .b[(1) as usize])
                == (3_f64))
    );
    let mut counted: UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>> = {
        let mut __v: UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut all_counted_16)) =
        (&mut counted as *mut UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>);
    emplace_counted_17(
        (&mut counted as *mut UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>),
    );
    emplace_counted_17(
        (&mut counted as *mut UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>),
    );
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut counted)
                .bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
            0_usize
        ))
        .seen)
            == (0_usize))
            && (((*UnsafeCxxVector::element(
                (&mut counted)
                    .bind::<LvalueRef<UnsafeCxxVector<Counted, UnsafeCxxStdAllocator<Counted>>>>(),
                1_usize
            ))
            .seen)
                == (1_usize))
    );
    let mut pointers: UnsafeCxxVector<*mut Chunk, UnsafeCxxStdAllocator<*mut Chunk>> = {
        let mut __v: UnsafeCxxVector<*mut Chunk, UnsafeCxxStdAllocator<*mut Chunk>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    push_addresses_19(
        (&mut pointers as *mut UnsafeCxxVector<*mut Chunk, UnsafeCxxStdAllocator<*mut Chunk>>),
        &mut chunks,
    );
    assert!(( ( ( ( UnsafeCxxVector::size((& mut pointers ).bind::<LvalueRef<Const<UnsafeCxxVector<*mut Chunk , UnsafeCxxStdAllocator<*mut Chunk > >>>>()) ) == ( 3_usize ) ) ) && ( ( ( (*UnsafeCxxVector::element((& mut pointers ).bind::<LvalueRef<UnsafeCxxVector<*mut Chunk , UnsafeCxxStdAllocator<*mut Chunk > >>>(), 0_usize )) ) == ( ( & mut (*UnsafeCxxVector::element((& mut chunks ).bind::<LvalueRef<UnsafeCxxVector<Chunk , UnsafeCxxStdAllocator<Chunk > >>>(), 0_usize )) as *mut Chunk ) ) ) ) ) && ( ( ( (*UnsafeCxxVector::element((& mut pointers ).bind::<LvalueRef<UnsafeCxxVector<*mut Chunk , UnsafeCxxStdAllocator<*mut Chunk > >>>(), 2_usize )) ) == ( ( & mut (*UnsafeCxxVector::element((& mut chunks ).bind::<LvalueRef<UnsafeCxxVector<Chunk , UnsafeCxxStdAllocator<Chunk > >>>(), 2_usize )) as *mut Chunk ) ) ) ) );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const all_counted_16);
}

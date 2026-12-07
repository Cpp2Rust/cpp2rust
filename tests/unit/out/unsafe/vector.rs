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
pub struct S {
    pub x: i32,
}
pub unsafe fn copy_0(mut copy_vector: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>) {}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Foo {
    pub a: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    pub b: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        unsafe {
            Foo {
                a: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
                b: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
pub struct Wrapped {
    pub v: i32,
}
impl Wrapped {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
}
pub unsafe fn exchange_1(
    x: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
    y: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
) {
    Swappable::swap(
        (x as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind()
            .as_ptr(),
        (y).bind(),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v1: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v1 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (0_usize))
    );
    assert!(UnsafeCxxVector::empty(
        (&mut v1 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
    ));
    UnsafeCxxVector::push_back(
        (&mut v1 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 1).bind(),
    );
    assert!(
        !(UnsafeCxxVector::empty(
            (&mut v1 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        ))
    );
    UnsafeCxxVector::pop_back(
        (&mut v1 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    assert!(UnsafeCxxVector::empty(
        (&mut v1 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
    ));
    let mut s1: usize = UnsafeCxxVector::size(
        (&mut v1 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
    );
    UnsafeCxxVector::resize(
        (&mut v1 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        100_usize,
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v1 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (100_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v1 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            99_usize
        )) == (0))
    );
    *UnsafeCxxVector::element(
        (&mut v1 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        0_usize,
    ) = 40;
    *UnsafeCxxVector::element(
        (&mut v1 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        99_usize,
    ) = 50;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v1 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (40))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v1 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            99_usize
        )) == (50))
    );
    let mut v2: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (0_usize))
    );
    UnsafeCxxVector::push_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 1).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 2).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 3).bind(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (3_usize))
    );
    UnsafeCxxVector::erase(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        )),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (2_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (2))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (3))
    );
    {
        let mut __tmp_4: i32 = 100;
        UnsafeCxxVector::insert(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin(
                (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            )),
            (&mut __tmp_4).bind(),
        )
    };
    copy_0({
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        CopyConstructible::copy_constructor(&raw mut __v, (&mut v2).bind());
        __v
    });
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (3_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (100))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (2))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            2_usize
        )) == (3))
    );
    let mut x: i32 = 7;
    UnsafeCxxVector::insert(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        <UnsafeRandomAccessIterator<i32>>::from(
            UnsafeCxxVector::begin(
                (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            )
            .iter_add(1_isize),
        ),
        (&mut x).bind(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (4_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (100))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (7))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            2_usize
        )) == (2))
    );
    {
        let mut __tmp_5: i32 = 9;
        UnsafeCxxVector::insert_fill(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::end(
                (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            )),
            2_usize,
            (&mut __tmp_5).bind(),
        )
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (6_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            4_usize
        )) == (9))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            5_usize
        )) == (9))
    );
    {
        let mut __list = UnsafeCxxInitializerList::new([11, 12, 13]);
        UnsafeCxxVector::insert_list(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            <UnsafeRandomAccessIterator<i32>>::from(
                UnsafeCxxVector::begin(
                    (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                )
                .iter_add(2_isize),
            ),
            ParameterObject::bind(&raw mut __list),
        )
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (9_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (7))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            2_usize
        )) == (11))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            3_usize
        )) == (12))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            4_usize
        )) == (13))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            5_usize
        )) == (2))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            8_usize
        )) == (9))
    );
    let mut src: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([21, 22]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    ({
        let ___position: UnsafeRandomAccessIterator<i32> =
            <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin(
                (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            ));
        let ___first: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
            (&mut src as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        );
        let ___last: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::end(
            (&mut src as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        );
        v2.insert_66_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____void(
            ___position,
            ___first,
            ___last,
        )
    });
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (11_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (21))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (22))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            2_usize
        )) == (100))
    );
    UnsafeCxxVector::erase(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        )),
    );
    UnsafeCxxVector::erase(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        )),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                UnsafeCxxVector::erase(
                    (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                    <UnsafeRandomAccessIterator<i32>>::from(
                        UnsafeCxxVector::begin(
                            (&mut v2
                                as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                                .bind(),
                        )
                        .iter_add(1_isize),
                    ),
                );
            }
            i.prefix_inc();
        }
    }
    UnsafeCxxVector::pop_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    UnsafeCxxVector::pop_back(
        (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (3_usize))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (100))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (2))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            2_usize
        )) == (3))
    );
    let mut s2: usize = UnsafeCxxVector::size(
        (&mut v2 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind(),
    );
    let mut v3: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (100_usize, (&mut 1).bind()));
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (100_usize))
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (100)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element(
                        (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                            .bind(),
                        (i as usize)
                    )) == (1))
                );
            }
            i.prefix_inc();
        }
    }
    let mut v4: UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>> = {
        let mut __v: UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (100_usize,));
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v4
                as LvalueRef<Const<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>>)
                .bind()
        )) == (100_usize))
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (UnsafeCxxVector::size(
                (&mut v4
                    as LvalueRef<
                        Const<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>,
                    >)
                    .bind(),
            )))
        {
            'for_body: {
                assert!(
                    (*UnsafeCxxVector::element(
                        (&mut v4
                            as LvalueRef<
                                UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>,
                            >)
                            .bind(),
                        (i as usize)
                    ))
                    .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    let mut v5: UnsafeCxxVector<*const i32, UnsafeCxxStdAllocator<*const i32>> = {
        let mut __v: UnsafeCxxVector<*const i32, UnsafeCxxStdAllocator<*const i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (100_usize,));
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v5
                as LvalueRef<
                    Const<UnsafeCxxVector<*const i32, UnsafeCxxStdAllocator<*const i32>>>,
                >)
                .bind()
        )) == (100_usize))
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < (UnsafeCxxVector::size(
                (&mut v5
                    as LvalueRef<
                        Const<UnsafeCxxVector<*const i32, UnsafeCxxStdAllocator<*const i32>>>,
                    >)
                    .bind(),
            )))
        {
            'for_body: {
                assert!(
                    (*UnsafeCxxVector::element(
                        (&mut v5
                            as LvalueRef<
                                UnsafeCxxVector<*const i32, UnsafeCxxStdAllocator<*const i32>>,
                            >)
                            .bind(),
                        (i as usize)
                    ))
                    .is_null()
                );
            }
            i.prefix_inc();
        }
    }
    let mut v6: UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>> = {
        let mut __v: UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (s2, (&mut 2_f64).bind()));
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v6 as LvalueRef<Const<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>>).bind()
        )) == (s2))
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < (s2)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element(
                        (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>)
                            .bind(),
                        (i as usize)
                    )) == (2_f64))
                );
            }
            i.prefix_inc();
        }
    }
    let mut v7: UnsafeCxxVector<(*const i32, i32), UnsafeCxxStdAllocator<(*const i32, i32)>> = {
        let mut __v: UnsafeCxxVector<(*const i32, i32), UnsafeCxxStdAllocator<(*const i32, i32)>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(&raw mut __v, (200_usize,));
        __v
    };
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v7
                as LvalueRef<
                    Const<
                        UnsafeCxxVector<
                            (*const i32, i32),
                            UnsafeCxxStdAllocator<(*const i32, i32)>,
                        >,
                    >,
                >)
                .bind()
        )) == (200_usize))
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (200_u32)) {
            'for_body: {
                assert!(
                    ((*UnsafeCxxVector::element(
                        (&mut v7
                            as LvalueRef<
                                UnsafeCxxVector<
                                    (*const i32, i32),
                                    UnsafeCxxStdAllocator<(*const i32, i32)>,
                                >,
                            >)
                            .bind(),
                        (i as usize)
                    )
                    .0)
                        .is_null())
                        && ((*UnsafeCxxVector::element(
                            (&mut v7
                                as LvalueRef<
                                    UnsafeCxxVector<
                                        (*const i32, i32),
                                        UnsafeCxxStdAllocator<(*const i32, i32)>,
                                    >,
                                >)
                                .bind(),
                            (i as usize)
                        )
                        .1) == (0))
                );
            }
            i.prefix_inc();
        }
    }
    let mut p1: *const f64 = (UnsafeCxxVector::data(
        (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
    ))
    .cast_const();
    assert!(((*p1) == (2_f64)));
    let mut p2: *mut i32 = UnsafeCxxVector::data(
        (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    assert!(((*p2) == (1)));
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (1))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (1))
    );
    (*p2) = (99_f64 as i32);
    assert!(((*p2) == (99)));
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (99))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (1))
    );
    p2.prefix_inc();
    (*p2) = 98;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (99))
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            1_usize
        )) == (98))
    );
    assert!(
        ((UnsafeCxxVector::capacity(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (100_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (100_usize))
    );
    UnsafeCxxVector::reserve(
        (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        200_usize,
    );
    assert!(
        ((UnsafeCxxVector::capacity(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (200_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (100_usize))
    );
    UnsafeCxxVector::reserve(
        (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        50_usize,
    );
    assert!(
        ((UnsafeCxxVector::capacity(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (200_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (100_usize))
    );
    UnsafeCxxVector::reserve(
        (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        200_usize,
    );
    assert!(
        ((UnsafeCxxVector::capacity(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (200_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (100_usize))
    );
    UnsafeCxxVector::reserve(
        (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        201_usize,
    );
    assert!(
        ((UnsafeCxxVector::capacity(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (201_usize))
    );
    assert!(
        ((UnsafeCxxVector::size(
            (&mut v3 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (100_usize))
    );
    assert!(
        ((*UnsafeCxxVector::back(
            (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind()
        )) == (3))
    );
    assert!(
        ((*UnsafeCxxVector::back(
            (&mut v3 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind()
        )) == (1))
    );
    assert!(
        (*UnsafeCxxVector::back(
            (&mut v4 as LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>)
                .bind()
        ))
        .is_null()
    );
    assert!(
        (*UnsafeCxxVector::back(
            (&mut v5 as LvalueRef<UnsafeCxxVector<*const i32, UnsafeCxxStdAllocator<*const i32>>>)
                .bind()
        ))
        .is_null()
    );
    assert!(
        ((*UnsafeCxxVector::back(
            (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind()
        )) == (2_f64))
    );
    let ref0: *mut f64 = &mut *UnsafeCxxVector::back(
        (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
    );
    (*ref0) = 5_f64;
    assert!(
        ((*UnsafeCxxVector::back(
            (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind()
        )) == (5_f64))
    );
    let mut x0: f64 = *UnsafeCxxVector::back(
        (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
    );
    assert!(((x0) == (5_f64)));
    x0 = 6_f64;
    assert!(
        ((*UnsafeCxxVector::back(
            (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind()
        )) == (5_f64))
    );
    let mut idx: i32 = 0;
    assert!(
        ((*UnsafeCxxVector::at(
            (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
            (idx as usize)
        )) == (2_f64))
    );
    assert!(
        ((*UnsafeCxxVector::at(
            (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
            (s2).wrapping_sub(1_usize)
        )) == (5_f64))
    );
    let ref1: *mut f64 = &mut *UnsafeCxxVector::at(
        (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
        (s2).wrapping_sub(1_usize),
    );
    (*ref1) += 1.5_f64;
    assert!(
        ((*UnsafeCxxVector::at(
            (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
            (s2).wrapping_sub(1_usize)
        )) == (6.5_f64))
    );
    let mut x1: f64 = *UnsafeCxxVector::at(
        (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
        (s2).wrapping_sub(1_usize),
    );
    assert!(((x1) == (6.5_f64)));
    x1 -= 1.5_f64;
    assert!(
        ((*UnsafeCxxVector::at(
            (&mut v6 as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>).bind(),
            (s2).wrapping_sub(1_usize)
        )) == (6.5_f64))
    );
    assert!(
        ((((s1).wrapping_add(s2)).wrapping_add(
            ((*UnsafeCxxVector::at(
                (&mut v2 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                0_usize
            )) as usize)
        )) == (103_usize))
    );
    let mut a: S = S { x: 1 };
    let mut pa: *mut S = (&mut a as *mut S);
    let mut v8: UnsafeCxxVector<*const *mut S, UnsafeCxxStdAllocator<*const *mut S>> = {
        let mut __v: UnsafeCxxVector<*const *mut S, UnsafeCxxStdAllocator<*const *mut S>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut v8
            as LvalueRef<UnsafeCxxVector<*const *mut S, UnsafeCxxStdAllocator<*const *mut S>>>)
            .bind(),
        (&mut { (&mut pa as *mut *mut S).cast_const() }).bind(),
    );
    assert!(
        (((*(**UnsafeCxxVector::element(
            (&mut v8
                as LvalueRef<UnsafeCxxVector<*const *mut S, UnsafeCxxStdAllocator<*const *mut S>>>)
                .bind(),
            0_usize
        )))
        .x) == (1))
    );
    let mut ppa: *mut *mut S = (&mut pa as *mut *mut S);
    let mut v9: UnsafeCxxVector<*mut *mut *mut S, UnsafeCxxStdAllocator<*mut *mut *mut S>> = {
        let mut __v: UnsafeCxxVector<*mut *mut *mut S, UnsafeCxxStdAllocator<*mut *mut *mut S>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut v9
            as LvalueRef<
                UnsafeCxxVector<*mut *mut *mut S, UnsafeCxxStdAllocator<*mut *mut *mut S>>,
            >)
            .bind(),
        (&mut { (&mut ppa as *mut *mut *mut S) }).bind(),
    );
    (*(*(**UnsafeCxxVector::element(
        (&mut v9
            as LvalueRef<
                UnsafeCxxVector<*mut *mut *mut S, UnsafeCxxStdAllocator<*mut *mut *mut S>>,
            >)
            .bind(),
        0_usize,
    ))))
    .x = 2;
    assert!(((a.x) == (2)));
    let mut v10: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([1, 2, 3]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let mut v11: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([4]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    Swappable::swap(
        (&mut v10 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind()
            .as_ptr(),
        (&mut v11).bind(),
    );
    assert!(
        ((((UnsafeCxxVector::size(
            (&mut v10 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>).bind()
        )) == (1_usize))
            && ((*UnsafeCxxVector::element(
                (&mut v10 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                0_usize
            )) == (4)))
            && ((UnsafeCxxVector::size(
                (&mut v11 as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (3_usize)))
            && ((*UnsafeCxxVector::element(
                (&mut v11 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                2_usize
            )) == (3))
    );
    let mut foo: Foo = <Foo>::default();
    UnsafeCxxVector::push_back(
        (&mut foo.a as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 5).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut foo.b as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 6).bind(),
    );
    UnsafeCxxVector::push_back(
        (&mut foo.b as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut 7).bind(),
    );
    Swappable::swap(
        (&mut foo.a as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
            .bind()
            .as_ptr(),
        (&mut foo.b).bind(),
    );
    assert!(
        (((UnsafeCxxVector::size(
            (&mut foo.a as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) == (2_usize))
            && ((*UnsafeCxxVector::element(
                (&mut foo.a as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                1_usize
            )) == (7)))
            && ((*UnsafeCxxVector::element(
                (&mut foo.b as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                0_usize
            )) == (5))
    );
    exchange_1(&mut foo.a, &mut v10);
    assert!(
        (((UnsafeCxxVector::size(
            (&mut foo.a as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind()
        )) == (1_usize))
            && ((*UnsafeCxxVector::element(
                (&mut foo.a as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                0_usize
            )) == (4)))
            && ((*UnsafeCxxVector::element(
                (&mut v10 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                1_usize
            )) == (7))
    );
    let mut v12: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut moved: i32 = 5;
    UnsafeCxxVector::push_back(
        (&mut v12 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        (&mut moved).bind(),
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v12 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (5))
            && ((moved) == (5))
    );
    let mut v13: UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>> = {
        let mut __v: UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    let mut moved_ptr: *mut i32 = (&mut moved as *mut i32);
    UnsafeCxxVector::push_back(
        (&mut v13 as LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>).bind(),
        (&mut moved_ptr).bind(),
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v13 as LvalueRef<UnsafeCxxVector<*mut i32, UnsafeCxxStdAllocator<*mut i32>>>)
                .bind(),
            0_usize
        )) == (&mut moved as *mut i32))
            && ((moved_ptr) == (&mut moved as *mut i32))
    );
    let mut v14: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([1, 2, 3]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    *UnsafeCxxVector::at(
        (&mut v14 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        0_usize,
    ) = ((*UnsafeCxxVector::at(
        (&mut v14 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        1_usize,
    )) + (*UnsafeCxxVector::back(
        (&mut v14 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    )));
    *UnsafeCxxVector::front(
        (&mut v14 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    ) += 1;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v14 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (6))
            && ((*UnsafeCxxVector::at(
                (&mut v14 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                2_usize
            )) == (3))
    );
    let mut v15: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([1, 2, 3]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let front: *mut i32 = &mut *UnsafeCxxVector::front(
        (&mut v15 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    );
    (*front) += 1;
    let mut vp: *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
        (&mut v15 as *mut UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>);
    *UnsafeCxxVector::back(
        (vp as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    ) = *UnsafeCxxVector::at(
        (vp as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        0_usize,
    );
    let mut last: *mut i32 = (&mut *UnsafeCxxVector::back(
        (vp as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
    ));
    (*last) += 1;
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut v15 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (2))
            && ((*UnsafeCxxVector::element(
                (&mut v15 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                2_usize
            )) == (3))
    );
    let mut v16: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([1, 2, 3, 4, 5, 6, 7, 8]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let mut after_v16: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
        let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
            ZeroInitialization::zero_init();
        Constructor::constructor(
            &raw mut __v,
            (ParameterObject::bind(
                (UnsafeCxxInitializerList::new([0]))
                    .bind()
                    .as_const_ptr()
                    .cast_mut(),
            ),),
        );
        __v
    };
    let mut inserted: UnsafeRandomAccessIterator<i32> = {
        let mut __tmp_11: i32 = 7;
        UnsafeCxxVector::insert(
            (&mut v16 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            <UnsafeRandomAccessIterator<i32>>::from(
                UnsafeCxxVector::begin(
                    (&mut v16 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                        .bind(),
                )
                .iter_add(1_isize),
            ),
            (&mut __tmp_11).bind(),
        )
    };
    (*inserted.iter_deref()) += 1;
    let mut nine: i32 = 9;
    let mut inserted_copy: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::insert(
        (&mut v16 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin(
            (&mut v16 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
        )),
        (&mut nine).bind(),
    );
    (*inserted_copy.iter_deref()) += 1;
    assert!(
        (((*UnsafeCxxVector::element(
            (&mut v16 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            0_usize
        )) == (10))
            && ((*UnsafeCxxVector::element(
                (&mut v16 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
                2_usize
            )) == (8)))
            && ((*UnsafeCxxVector::element(
                (&mut after_v16 as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                    .bind(),
                0_usize
            )) == (0))
    );
    {
        let mut ints: [i32; 3] = [1, 2, 3];
        let mut longs: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> = {
            let mut __v: UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (ParameterObject::bind(
                    (UnsafeCxxInitializerList::new([10_i64, 20_i64]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        };
        let mut pos: UnsafeRandomAccessIterator<i64> = ({
            let ___position: UnsafeRandomAccessIterator<i64> =
                <UnsafeRandomAccessIterator<i64>>::from(
                    UnsafeCxxVector::begin(
                        (&mut longs as LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>)
                            .bind(),
                    )
                    .iter_add(1_isize),
                );
            let ___first: *mut i32 = ints.as_mut_ptr();
            let ___last: *mut i32 = ints.as_mut_ptr().offset((3) as isize);
            longs.insert_66_int_ptr_void(___position, ___first, ___last)
        });
        assert!(
            ((((UnsafeCxxVector::size(
                (&mut longs as LvalueRef<Const<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>)
                    .bind()
            )) == (5_usize))
                && ((*pos.iter_deref()) == (1_i64)))
                && ((*UnsafeCxxVector::element(
                    (&mut longs as LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>)
                        .bind(),
                    3_usize
                )) == (3_i64)))
                && ((*UnsafeCxxVector::element(
                    (&mut longs as LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>)
                        .bind(),
                    4_usize
                )) == (20_i64))
        );
        let mut more: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (ParameterObject::bind(
                    (UnsafeCxxInitializerList::new([4, 5]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        };
        ({
            let ___position: UnsafeRandomAccessIterator<i64> =
                <UnsafeRandomAccessIterator<i64>>::from(UnsafeCxxVector::end(
                    (&mut longs as LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>)
                        .bind(),
                ));
            let ___first: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
                (&mut more as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            );
            let ___last: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::end(
                (&mut more as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            );
            longs.insert_66_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____void(
                ___position,
                ___first,
                ___last,
            )
        });
        assert!(
            ((UnsafeCxxVector::size(
                (&mut longs as LvalueRef<Const<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>>)
                    .bind()
            )) == (7_usize))
                && ((*UnsafeCxxVector::element(
                    (&mut longs as LvalueRef<UnsafeCxxVector<i64, UnsafeCxxStdAllocator<i64>>>)
                        .bind(),
                    6_usize
                )) == (5_i64))
        );
        let mut doubles: UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>> = {
            let mut __v: UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        };
        ({
            let ___position: UnsafeRandomAccessIterator<f64> =
                <UnsafeRandomAccessIterator<f64>>::from(UnsafeCxxVector::begin(
                    (&mut doubles as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>)
                        .bind(),
                ));
            let ___first: *mut i32 = ints.as_mut_ptr();
            let ___last: *mut i32 = ints.as_mut_ptr().offset((2) as isize);
            doubles.insert_66_int_ptr_void(___position, ___first, ___last)
        });
        assert!(
            ((UnsafeCxxVector::size(
                (&mut doubles
                    as LvalueRef<Const<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>>)
                    .bind()
            )) == (2_usize))
                && ((*UnsafeCxxVector::element(
                    (&mut doubles as LvalueRef<UnsafeCxxVector<f64, UnsafeCxxStdAllocator<f64>>>)
                        .bind(),
                    1_usize
                )) == (2_f64))
        );
        let mut wrapped: UnsafeCxxVector<Wrapped, UnsafeCxxStdAllocator<Wrapped>> = {
            let mut __v: UnsafeCxxVector<Wrapped, UnsafeCxxStdAllocator<Wrapped>> =
                ZeroInitialization::zero_init();
            DefaultConstructible::default_constructor(&raw mut __v);
            __v
        };
        ({
            let ___position: UnsafeRandomAccessIterator<Wrapped> =
                <UnsafeRandomAccessIterator<Wrapped>>::from(UnsafeCxxVector::begin(
                    (&mut wrapped
                        as LvalueRef<UnsafeCxxVector<Wrapped, UnsafeCxxStdAllocator<Wrapped>>>)
                        .bind(),
                ));
            let ___first: *mut i32 = ints.as_mut_ptr();
            let ___last: *mut i32 = ints.as_mut_ptr().offset((3) as isize);
            wrapped.insert_66_int_ptr_void(___position, ___first, ___last)
        });
        assert!(
            ((UnsafeCxxVector::size(
                (&mut wrapped
                    as LvalueRef<Const<UnsafeCxxVector<Wrapped, UnsafeCxxStdAllocator<Wrapped>>>>)
                    .bind()
            )) == (3_usize))
                && ((*UnsafeCxxVector::element(
                    (&mut wrapped
                        as LvalueRef<UnsafeCxxVector<Wrapped, UnsafeCxxStdAllocator<Wrapped>>>)
                        .bind(),
                    2_usize
                )
                .v) == (3))
        );
        let mut same: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> = {
            let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                ZeroInitialization::zero_init();
            Constructor::constructor(
                &raw mut __v,
                (ParameterObject::bind(
                    (UnsafeCxxInitializerList::new([7]))
                        .bind()
                        .as_const_ptr()
                        .cast_mut(),
                ),),
            );
            __v
        };
        ({
            let ___position: UnsafeRandomAccessIterator<i32> =
                <UnsafeRandomAccessIterator<i32>>::from(UnsafeCxxVector::begin(
                    (&mut same as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                        .bind(),
                ));
            let ___first: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::begin(
                (&mut more as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            );
            let ___last: UnsafeRandomAccessIterator<i32> = UnsafeCxxVector::end(
                (&mut more as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>).bind(),
            );
            same.insert_66_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____void(
                ___position,
                ___first,
                ___last,
            )
        });
        assert!(
            (((UnsafeCxxVector::size(
                (&mut same as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                    .bind()
            )) == (3_usize))
                && ((*UnsafeCxxVector::element(
                    (&mut same as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                        .bind(),
                    0_usize
                )) == (4)))
                && ((*UnsafeCxxVector::element(
                    (&mut same as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                        .bind(),
                    2_usize
                )) == (7))
        );
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

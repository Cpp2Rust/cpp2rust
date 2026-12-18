#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut made_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut visits_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<i32 >, i32 )]
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = (counter.as_ptr() as *mut i32);
        (&raw mut (*this).value).write({
            (*counter) += amount;
            (*counter)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)).prefix_inc();
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn receiver_2(m: LvalueRef<Map<i32, (i32, Item)>>) -> LvalueRef<Map<i32, (i32, Item)>> {
    let m = (m.as_ptr() as *mut Map<i32, (i32, Item)>);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
    return LvalueRef::bind(m);
}
pub unsafe fn place_3(n: LvalueRef<i32>) -> LvalueRef<i32> {
    let n = (n.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
    return LvalueRef::bind(n);
}
pub static mut temporary_calls_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Temporary {
    pub n: i32,
    pub data: [i32; 2],
}
impl Temporary {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(5);
        (&raw mut (*this).data).write([6, 7]);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
pub struct Nested {
    pub inner: Temporary,
}
impl Nested {
    pub unsafe fn constructor_1(this: *mut Self) {
        Temporary::constructor_1(&raw mut (*this).inner);
    }
}
pub unsafe fn make_temporary_5() -> Temporary {
    return {
        let mut __v: Temporary = ZeroInitialization::zero_init();
        Temporary::constructor_1(&raw mut __v);
        __v
    };
}
pub unsafe fn make_nested_6() -> Nested {
    return {
        let mut __v: Nested = ZeroInitialization::zero_init();
        Nested::constructor_1(&raw mut __v);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Owner {
    pub ptr: Option<Box<Temporary>>,
}
impl Owner {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ptr).write(Some(Box::new({
            let mut __v: Temporary = ZeroInitialization::zero_init();
            Temporary::constructor_1(&raw mut __v);
            __v
        })));
    }
    pub unsafe fn value(this: LvalueRef<Self>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *mut Owner);
        return LvalueRef::bind(
            &(*((*this).ptr)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const Temporary as *mut Temporary
                }))
            .n,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Constructors)]
#[constructor(constructor_1)]
pub struct Noncopy {
    pub n: i32,
}
impl Noncopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Noncopy {
    fn default() -> Self {
        unsafe { Noncopy { n: 5 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<i32 >>)]
pub struct Held {
    pub ptr: *const i32,
}
impl Held {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, n: LvalueRef<Const<i32>>) {
        let n = (n.as_ptr() as *const i32);
        (&raw mut (*this).ptr).write((n));
    }
    pub unsafe fn constructor_3(this: *mut Self, n: *const [i32; 2], mut _a1: i32) {
        (&raw mut (*this).ptr).write((*n).as_ptr());
    }
}
impl Default for Held {
    fn default() -> Self {
        unsafe {
            Held {
                ptr: std::ptr::null(),
            }
        }
    }
}
pub static mut global_values_7: std::cell::LazyCell<Map<i32, (i32, i32)>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Map<i32, (i32, i32)> = Map::new();
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7),
                ))
            });
            __static
        }
    });
pub static mut global_key_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut conditional_key_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut owned_key_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut global_a_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_b_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_choose_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut global_temporary_14: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_1: Temporary = ZeroInitialization::zero_init());
            match ((&mut (*temporary!(__tmp_1 = make_temporary_5())).n as *mut i32),) {
                (__tmp_0,) => (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7))
                    .try_emplace(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_8)),
                        || (*__tmp_0),
                    ),
            }
        }
    });
pub static mut global_conditional_15: std::cell::LazyCell<(
    BidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    match (
        (if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_13)) {
            (&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)).prefix_inc())
                as *mut i32)
        } else {
            (&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)).prefix_inc())
                as *mut i32)
        } as *mut i32),
    ) {
        (__tmp_2,) => (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7))
            .try_emplace(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_9)),
                || (*__tmp_2),
            ),
    }
});
pub static mut global_owned_16: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_4: Option<Box<Temporary>> = ZeroInitialization::zero_init());
            match ((&mut (*(*temporary!(
                __tmp_4 = Some(Box::new({
                    let mut __v: Temporary = ZeroInitialization::zero_init();
                    Temporary::constructor_1(&raw mut __v);
                    __v
                }))
            ))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const Temporary as *mut Temporary
            }))
            .n as *mut i32),)
            {
                (__tmp_3,) => (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7))
                    .try_emplace(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut owned_key_10)),
                        || (*__tmp_3),
                    ),
            }
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(
        ((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut global_temporary_14
        )) as *const (BidirectionalIterator<(i32, i32)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut global_temporary_14
                ))
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (5)))
    );
    assert!(
        ((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_16))
            as *const (BidirectionalIterator<(i32, i32)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut global_owned_16
                ))
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (5)))
    );
    assert!(
        ((((*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut global_conditional_15
        )) as *const (BidirectionalIterator<(i32, i32)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut global_conditional_15
                ))
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)) == (1)))
    );
    let mut m: Map<i32, (i32, Item)> = Map::new();
    let _dtor_m = std::mem::DropGuard::new(&raw mut m, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_6 = 3) as *mut i32),) {
            (__tmp_5,) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(&mut counter), (*__tmp_5));
                __v
            }),
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) = 0;
    let mut hit: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        match (
            (((receiver_2(LvalueRef::bind(&mut m))).as_ptr() as *mut Map<i32, (i32, Item)>)
                as *mut Map<i32, (i32, Item)>),
            ({
                let __tmp_9 = ((place_3(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32);
                (*__tmp_9).prefix_inc();
                __tmp_9
            } as *mut i32),
            (temporary!(__tmp_11 = 2) as *mut i32),
        ) {
            (__tmp_7, __tmp_8, __tmp_10) => (*__tmp_7).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_8), (*__tmp_10));
                __v
            }),
        }
    };
    assert!(
        (((((counter) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (2)))
            && (!(*(((&raw const (*(&mut hit
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    key.prefix_inc();
    let mut inserted: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        match (
            ({
                let __tmp_13 = &mut counter;
                (*__tmp_13).prefix_inc();
                __tmp_13
            } as *mut i32),
            (temporary!(__tmp_15 = 2) as *mut i32),
        ) {
            (__tmp_12, __tmp_14) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_12), (*__tmp_14));
                __v
            }),
        }
    };
    assert!(
        ((((counter) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (*(((&raw const (*(&mut inserted
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
    );
    let mut assigned: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        match (
            (match ({ 9 }, (&mut counter as *mut i32)) {
                (__tmp_18, __tmp_17) => {
                    __tmp_17.write(__tmp_18);
                    __tmp_17
                }
            } as *mut i32),
            (temporary!(__tmp_20 = 2) as *mut i32),
        ) {
            (__tmp_16, __tmp_19) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_16), (*__tmp_19));
                __v
            }),
        }
    };
    assert!(
        ((((counter) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (!(*(((&raw const (*(&mut assigned
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    key.prefix_inc();
    let mut compound: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
        match (
            (match ({ 4 }, (&mut counter as *mut i32)) {
                (__tmp_23, __tmp_22) => {
                    __tmp_22.write((*__tmp_22) + __tmp_23);
                    __tmp_22
                }
            } as *mut i32),
            (temporary!(__tmp_25 = 2) as *mut i32),
        ) {
            (__tmp_21, __tmp_24) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_21), (*__tmp_24));
                __v
            }),
        }
    };
    assert!(
        ((((counter) == (15))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (2)))
            && (*(((&raw const (*(&mut compound
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
    );
    assert!(
        ((((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut inserted
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, Item)>)))
                .bind_lvalue_const()
        )
        .as_ptr() as *const (i32, Item)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Item))
            .value)
            == (7))
            && (((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut compound
                    as *const (BidirectionalIterator<(i32, Item)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, Item)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, Item)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Item))
                .value)
                == (15)))
    );
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
        match (
            ({
                let __tmp_27 = &mut array[(index.postfix_inc()) as usize];
                (*__tmp_27).prefix_inc();
                __tmp_27
            } as *mut i32),
            (temporary!(__tmp_29 = 3) as *mut i32),
        ) {
            (__tmp_26, __tmp_28) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_26), (*__tmp_28));
                __v
            }),
        }
    };
    assert!(
        ((((index) == (1)) && ((array[(0) as usize]) == (4)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (3)))
    );
    key.prefix_inc();
    {
        temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
        match (
            (match (
                { 5 },
                (&mut array[(index.postfix_inc()) as usize] as *mut i32),
            ) {
                (__tmp_32, __tmp_31) => {
                    __tmp_31.write(__tmp_32);
                    __tmp_31
                }
            } as *mut i32),
            (temporary!(__tmp_34 = 3) as *mut i32),
        ) {
            (__tmp_30, __tmp_33) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_30), (*__tmp_33));
                __v
            }),
        }
    };
    assert!(
        ((((index) == (2)) && ((array[(1) as usize]) == (8)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_39: i32 = ZeroInitialization::zero_init());
        match (
            (match ({ ((counter) + (1)) }, (&mut counter as *mut i32)) {
                (__tmp_37, __tmp_36) => {
                    __tmp_36.write(__tmp_37);
                    __tmp_36
                }
            } as *mut i32),
            (temporary!(__tmp_39 = 3) as *mut i32),
        ) {
            (__tmp_35, __tmp_38) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_35), (*__tmp_38));
                __v
            }),
        }
    };
    assert!(
        (((counter) == (16)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut choose: bool = false;
    {
        temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
        match (
            (if choose {
                (&mut (*a.prefix_inc()) as *mut i32)
            } else {
                (&mut (*b.prefix_inc()) as *mut i32)
            } as *mut i32),
            (temporary!(__tmp_42 = 3) as *mut i32),
        ) {
            (__tmp_40, __tmp_41) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_40), (*__tmp_41));
                __v
            }),
        }
    };
    assert!(
        ((((a) == (0)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    choose = true;
    {
        temporary!(__tmp_45: i32 = ZeroInitialization::zero_init());
        match (
            (if choose {
                (&mut (*a.prefix_inc()) as *mut i32)
            } else {
                (&mut (*b.prefix_inc()) as *mut i32)
            } as *mut i32),
            (temporary!(__tmp_45 = 3) as *mut i32),
        ) {
            (__tmp_43, __tmp_44) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_43), (*__tmp_44));
                __v
            }),
        }
    };
    assert!(
        ((((a) == (1)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
        match (
            ({
                counter.postfix_inc();
                &mut counter
            } as *mut i32),
            (temporary!(__tmp_48 = 3) as *mut i32),
        ) {
            (__tmp_46, __tmp_47) => (m).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_46), (*__tmp_47));
                __v
            }),
        }
    };
    assert!(
        (((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    let mut unsigned_map: Map<i32, (i32, u32)> = Map::new();
    let _dtor_unsigned_map = std::mem::DropGuard::new(&raw mut unsigned_map, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut n: u32 = !0_u32;
    let mut wrapped: (BidirectionalIterator<(i32, u32)>, bool) =
        match ((match ({ 1_u32 }, (&mut n as *mut u32)) {
            (__tmp_51, __tmp_50) => {
                __tmp_50.write((*__tmp_50).wrapping_add(__tmp_51));
                __tmp_50
            }
        } as *mut u32),)
        {
            (__tmp_49,) => (unsigned_map).try_emplace((key), || (*__tmp_49)),
        };
    assert!(
        (((n) == (0_u32))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut wrapped
                    as *const (BidirectionalIterator<(i32, u32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, u32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, u32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut u32))
                == (0_u32)))
    );
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    let mut narrowed: (BidirectionalIterator<(i32, u32)>, bool) = match ((match (
        { 2 },
        (&mut bytes[(index.postfix_inc()) as usize] as *mut u8),
    ) {
        (__tmp_54, __tmp_53) => {
            __tmp_53.write((((*__tmp_53) as i32) + __tmp_54) as u8);
            __tmp_53
        }
    } as *mut u8),)
    {
        (__tmp_52,) => (unsigned_map).try_emplace((key), || ((*__tmp_52) as u32)),
    };
    assert!(
        ((((index) == (1)) && ((bytes[(0) as usize] as i32) == (1)))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut narrowed
                    as *const (BidirectionalIterator<(i32, u32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, u32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, u32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut u32))
                == (1_u32)))
    );
    let mut changed: Map<i32, (i32, i32)> = Map::new();
    let _dtor_changed = std::mem::DropGuard::new(&raw mut changed, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (*(((changed).subscript(&(key), || 0_i32).bind_lvalue()).as_ptr() as *mut i32)) = 10;
    let mut effects: i32 = 0;
    let mut erased: (BidirectionalIterator<(i32, i32)>, bool) = match (({
        (changed).erase_key(&(key));
        {
            let __tmp_56 = &mut effects;
            (*__tmp_56).prefix_inc();
            __tmp_56
        }
    } as *mut i32),)
    {
        (__tmp_55,) => (changed).try_emplace((key), || (*__tmp_55)),
    };
    assert!(
        ((((effects) == (1))
            && (*(((&raw const (*(&mut erased
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut erased
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (1)))
    );
    let mut updated: (BidirectionalIterator<(i32, i32)>, bool) = match (({
        (*(((changed).subscript(&(key), || 0_i32).bind_lvalue()).as_ptr() as *mut i32))
            .prefix_inc();
        {
            let __tmp_58 = &mut effects;
            (*__tmp_58).prefix_inc();
            __tmp_58
        }
    } as *mut i32),)
    {
        (__tmp_57,) => (changed).try_emplace((key), || (*__tmp_57)),
    };
    assert!(
        ((((effects) == (2))
            && (!(*(((&raw const (*(&mut updated
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut updated
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (2)))
    );
    let mut pointers: Map<i32, (i32, *mut i32)> = Map::new();
    let _dtor_pointers = std::mem::DropGuard::new(&raw mut pointers, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut p: *mut i32 = array.as_mut_ptr();
    let mut pointer: (BidirectionalIterator<(i32, *mut i32)>, bool) =
        match ((match ({ 1 }, (&mut p as *mut *mut i32)) {
            (__tmp_61, __tmp_60) => {
                __tmp_60.write((*__tmp_60).offset((__tmp_61 as isize)));
                __tmp_60
            }
        } as *mut *mut i32),)
        {
            (__tmp_59,) => (pointers).try_emplace((key), || (*__tmp_59)),
        };
    assert!(
        (((p) == (array.as_mut_ptr().offset((1) as isize)))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut pointer
                    as *const (BidirectionalIterator<(i32, *mut i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr()
                    as *mut BidirectionalIterator<(i32, *mut i32)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, *mut i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut *mut i32))
                == (p)))
    );
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = std::mem::DropGuard::new(&raw mut values, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(((values).subscript(&(k), || 0_i32).bind_lvalue()).as_ptr()
                                as *mut i32)) = 42;
                        }
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let mut nested: i32 = 0;
                let mut r0: (BidirectionalIterator<(i32, i32)>, bool) = match (({
                    let __tmp_63 = &mut moved;
                    (*__tmp_63).prefix_inc();
                    __tmp_63
                }
                    as *mut i32),)
                {
                    (__tmp_62,) => (values).try_emplace((keys[(0) as usize]), || (*__tmp_62)),
                };
                let mut r1: (BidirectionalIterator<(i32, i32)>, bool) = match (({
                    let __tmp_65 = &mut forwarded;
                    (*__tmp_65).prefix_inc();
                    __tmp_65
                }
                    as *mut i32),)
                {
                    (__tmp_64,) => (values).try_emplace((keys[(1) as usize]), || (*__tmp_64)),
                };
                let mut r2: (BidirectionalIterator<(i32, i32)>, bool) = match (({
                    let __tmp_67 = &mut xvalue;
                    (*__tmp_67).prefix_inc();
                    __tmp_67
                }
                    as *mut i32),)
                {
                    (__tmp_66,) => (values).try_emplace((keys[(2) as usize]), || (*__tmp_66)),
                };
                let mut r3: (BidirectionalIterator<(i32, i32)>, bool) = match (({
                    let __tmp_69 = &mut lvalue;
                    (*__tmp_69).prefix_inc();
                    __tmp_69
                }
                    as *mut i32),)
                {
                    (__tmp_68,) => (values).try_emplace((keys[(3) as usize]), || (*__tmp_68)),
                };
                let mut r4: (BidirectionalIterator<(i32, i32)>, bool) =
                    match ((match ({ 5 }, (&mut assigned as *mut i32)) {
                        (__tmp_72, __tmp_71) => {
                            __tmp_71.write(__tmp_72);
                            __tmp_71
                        }
                    } as *mut i32),)
                    {
                        (__tmp_70,) => (values).try_emplace((keys[(4) as usize]), || (*__tmp_70)),
                    };
                let mut r5: (BidirectionalIterator<(i32, i32)>, bool) =
                    match ((match ({ 1 }, (&mut nested as *mut i32)) {
                        (__tmp_75, __tmp_74) => {
                            __tmp_74.write((*__tmp_74) + __tmp_75);
                            __tmp_74
                        }
                    } as *mut i32),)
                    {
                        (__tmp_73,) => (values).try_emplace((keys[(5) as usize]), || (*__tmp_73)),
                    };
                assert!(
                    (((((((moved) == (1)) && ((forwarded) == (1))) && ((xvalue) == (1)))
                        && ((lvalue) == (1)))
                        && ((assigned) == (5)))
                        && ((nested) == (1)))
                );
                assert!(
                    ((((((((*(((&raw const (*(&mut r0
                        as *const (BidirectionalIterator<(i32, i32)>, bool)))
                        .1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut r1
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r2
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r3
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r4
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut r5
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!(
                            ((*(((values).subscript(&(k), || 0_i32).bind_lvalue()).as_ptr()
                                as *mut i32))
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((k) == (4)) { 5 } else { 1 }
                                }))
                        );
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut selected: Map<i32, (i32, Item)> = Map::new();
                            let _dtor_selected =
                                std::mem::DropGuard::new(&raw mut selected, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            let keys: [i32; 3] = [0, 1, 2];
                            if (hit != 0) {
                                {
                                    let mut __begin4: *const i32 = keys.as_ptr();
                                    let mut __end4: *const i32 =
                                        keys.as_ptr().offset((3_i64) as isize);
                                    'loop_: for _ in Iterator::new(
                                        (&mut __begin4).bind_lvalue(),
                                        (&mut __end4).bind_lvalue_const(),
                                    ) {
                                        let mut k: i32 = (*__begin4);
                                        (*(((selected)
                                            .subscript(&(k), || <Item>::default_constructed())
                                            .bind_lvalue())
                                        .as_ptr()
                                            as *mut Item))
                                            .value = 42;
                                    }
                                }
                            }
                            let mut a: i32 = 0;
                            let mut b: i32 = 0;
                            let mut c: i32 = 0;
                            let mut d: i32 = 0;
                            let mut e: i32 = 0;
                            let mut f: i32 = 0;
                            let mut prefix: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_78: i32 = ZeroInitialization::zero_init());
                                match (
                                    (if (choose != 0) {
                                        (&mut (*a.prefix_inc()) as *mut i32)
                                    } else {
                                        (&mut (*b.prefix_inc()) as *mut i32)
                                    } as *mut i32),
                                    (temporary!(__tmp_78 = 2) as *mut i32),
                                ) {
                                    (__tmp_76, __tmp_77) => {
                                        (selected).try_emplace((keys[(0) as usize]), || {
                                            let mut __v: Item = ZeroInitialization::zero_init();
                                            Item::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_76),
                                                (*__tmp_77),
                                            );
                                            __v
                                        })
                                    }
                                }
                            };
                            let mut assignment: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_85: i32 = ZeroInitialization::zero_init());
                                match (
                                    (if (choose != 0) {
                                        (&mut (*(match ({ 5 }, (&mut c as *mut i32)) {
                                            (__tmp_81, __tmp_80) => {
                                                __tmp_80.write(__tmp_81);
                                                __tmp_80
                                            }
                                        })) as *mut i32)
                                    } else {
                                        (&mut (*(match ({ 6 }, (&mut d as *mut i32)) {
                                            (__tmp_83, __tmp_82) => {
                                                __tmp_82.write(__tmp_83);
                                                __tmp_82
                                            }
                                        })) as *mut i32)
                                    } as *mut i32),
                                    (temporary!(__tmp_85 = 2) as *mut i32),
                                ) {
                                    (__tmp_79, __tmp_84) => {
                                        (selected).try_emplace((keys[(1) as usize]), || {
                                            let mut __v: Item = ZeroInitialization::zero_init();
                                            Item::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_79),
                                                (*__tmp_84),
                                            );
                                            __v
                                        })
                                    }
                                }
                            };
                            let mut compound: (BidirectionalIterator<(i32, Item)>, bool) = {
                                temporary!(__tmp_92: i32 = ZeroInitialization::zero_init());
                                match (
                                    (if (choose != 0) {
                                        (&mut (*(match ({ 1 }, (&mut e as *mut i32)) {
                                            (__tmp_88, __tmp_87) => {
                                                __tmp_87.write((*__tmp_87) + __tmp_88);
                                                __tmp_87
                                            }
                                        })) as *mut i32)
                                    } else {
                                        (&mut (*(match ({ 2 }, (&mut f as *mut i32)) {
                                            (__tmp_90, __tmp_89) => {
                                                __tmp_89.write((*__tmp_89) + __tmp_90);
                                                __tmp_89
                                            }
                                        })) as *mut i32)
                                    } as *mut i32),
                                    (temporary!(__tmp_92 = 2) as *mut i32),
                                ) {
                                    (__tmp_86, __tmp_91) => {
                                        (selected).try_emplace((keys[(2) as usize]), || {
                                            let mut __v: Item = ZeroInitialization::zero_init();
                                            Item::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_86),
                                                (*__tmp_91),
                                            );
                                            __v
                                        })
                                    }
                                }
                            };
                            assert!(
                                (((a)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((b)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 1 } else { 3 })
                                        })))
                            );
                            assert!(
                                (((c)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 5 } else { 7 })
                                    } else {
                                        0
                                    }))
                                    && ((d)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 6 } else { 8 })
                                        })))
                            );
                            assert!(
                                (((e)
                                    == (if (choose != 0) {
                                        (if (hit != 0) { 1 } else { 3 })
                                    } else {
                                        0
                                    }))
                                    && ((f)
                                        == (if (choose != 0) {
                                            0
                                        } else {
                                            (if (hit != 0) { 2 } else { 4 })
                                        })))
                            );
                            assert!(
                                (((((*(((&raw const (*(&mut prefix
                                    as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                    .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut bool))
                                    as i32)
                                    == (!(hit != 0) as i32))
                                    && (((*(((&raw const (*(&mut assignment
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut bool))
                                        as i32)
                                        == (!(hit != 0) as i32)))
                                    && (((*(((&raw const (*(&mut compound
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .1)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut bool))
                                        as i32)
                                        == (!(hit != 0) as i32)))
                            );
                            assert!(
                                (((*(((&raw const (*(Indirection::indirection(
                                    (&mut (*(((&raw const (*(&mut prefix
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .0)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut BidirectionalIterator<(i32, Item)>)))
                                        .bind_lvalue_const()
                                )
                                .as_ptr()
                                    as *const (i32, Item)))
                                    .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut Item))
                                    .value)
                                    == (if (hit != 0) { 42 } else { 3 }))
                            );
                            assert!(
                                (((*(((&raw const (*(Indirection::indirection(
                                    (&mut (*(((&raw const (*(&mut assignment
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .0)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut BidirectionalIterator<(i32, Item)>)))
                                        .bind_lvalue_const()
                                )
                                .as_ptr()
                                    as *const (i32, Item)))
                                    .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut Item))
                                    .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 7 } else { 8 }
                                    }))
                            );
                            assert!(
                                (((*(((&raw const (*(Indirection::indirection(
                                    (&mut (*(((&raw const (*(&mut compound
                                        as *const (BidirectionalIterator<(i32, Item)>, bool)))
                                        .0)
                                        .bind_lvalue_const())
                                    .as_ptr()
                                        as *mut BidirectionalIterator<(i32, Item)>)))
                                        .bind_lvalue_const()
                                )
                                .as_ptr()
                                    as *const (i32, Item)))
                                    .1)
                                    .bind_lvalue_const())
                                .as_ptr() as *mut Item))
                                    .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 3 } else { 4 }
                                    }))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = std::mem::DropGuard::new(&raw mut values, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                let keys: [i32; 3] = [0, 1, 2];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((3_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(((values).subscript(&(k), || 0_i32).bind_lvalue()).as_ptr()
                                as *mut i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                let mut member: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_94: Temporary = ZeroInitialization::zero_init());
                    match ((&mut (*temporary!(__tmp_94 = make_temporary_5())).n as *mut i32),) {
                        (__tmp_93,) => (values).try_emplace((keys[(0) as usize]), || (*__tmp_93)),
                    }
                };
                let mut nested: (BidirectionalIterator<(i32, i32)>, bool) =
                    match ((&mut make_nested_6().inner.n as *mut i32),) {
                        (__tmp_95,) => (values).try_emplace((keys[(1) as usize]), || (*__tmp_95)),
                    };
                let mut element: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_97: Temporary = ZeroInitialization::zero_init());
                    match ((&mut (*(temporary!(__tmp_97 = make_temporary_5()))).data
                        [(index.postfix_inc()) as usize] as *mut i32),)
                    {
                        (__tmp_96,) => (values).try_emplace((keys[(2) as usize]), || (*__tmp_96)),
                    }
                };
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (3)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((*(((&raw const (*(&mut member
                        as *const (BidirectionalIterator<(i32, i32)>, bool)))
                        .1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut nested
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut element
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                );
                assert!(
                    ((((*(((&raw const (*(Indirection::indirection(
                        (&mut (*(((&raw const (*(&mut member
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .0)
                            .bind_lvalue_const())
                        .as_ptr()
                            as *mut BidirectionalIterator<(i32, i32)>)))
                            .bind_lvalue_const()
                    )
                    .as_ptr() as *const (i32, i32)))
                        .1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut i32))
                        == (if (hit != 0) { 42 } else { 5 }))
                        && ((*(((&raw const (*(Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut nested
                                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                                .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                            as *const (i32, i32)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut i32))
                            == (if (hit != 0) { 42 } else { 5 })))
                        && ((*(((&raw const (*(Indirection::indirection(
                            (&mut (*(((&raw const (*(&mut element
                                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                                .0)
                                .bind_lvalue_const())
                            .as_ptr()
                                as *mut BidirectionalIterator<(i32, i32)>)))
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                            as *const (i32, i32)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut i32))
                            == (if (hit != 0) { 42 } else { 6 })))
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_references =
                                std::mem::DropGuard::new(&raw mut references, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                (references).try_emplace((key), || {
                                    let mut __v: Held = ZeroInitialization::zero_init();
                                    Held::constructor_2(&raw mut __v, LvalueRef::bind(&ordinary));
                                    __v
                                });
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_99: Temporary = ZeroInitialization::zero_init());
                                {
                                    match ((if (choose != 0) {
                                        (&mut make_nested_6().inner.n as *mut i32)
                                    } else {
                                        (&mut (*(temporary!(__tmp_99 = make_temporary_5()))).data
                                            [(index.postfix_inc()) as usize]
                                            as *mut i32)
                                    } as *mut i32),)
                                    {
                                        (__tmp_98,) => (references).try_emplace((key), || {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_98),
                                            );
                                            __v
                                        }),
                                    };
                                    value = (*(*(((references)
                                        .subscript(&(key), || <Held>::default_constructed())
                                        .bind_lvalue())
                                    .as_ptr()
                                        as *mut Held))
                                        .ptr)
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let mut arrays: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_arrays =
                                std::mem::DropGuard::new(&raw mut arrays, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                {
                                    temporary!(__tmp_101: i32 = ZeroInitialization::zero_init());
                                    match ((temporary!(__tmp_101 = 0) as *mut i32),) {
                                        (__tmp_100,) => (arrays).try_emplace((key), || {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_3(
                                                &raw mut __v,
                                                &ordinary_array,
                                                (*__tmp_100),
                                            );
                                            __v
                                        }),
                                    }
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            {
                                temporary!(__tmp_103: Temporary = ZeroInitialization::zero_init());
                                temporary!(__tmp_105: i32 = ZeroInitialization::zero_init());
                                {
                                    match (
                                        (if (choose != 0) {
                                            (&mut make_nested_6().inner.data as *mut [i32; 2])
                                        } else {
                                            (&mut (*temporary!(__tmp_103 = make_temporary_5())).data
                                                as *mut [i32; 2])
                                        }
                                            as *mut [i32; 2]),
                                        (temporary!(__tmp_105 = 0) as *mut i32),
                                    ) {
                                        (__tmp_102, __tmp_104) => {
                                            (arrays).try_emplace((key), || {
                                                let mut __v: Held = ZeroInitialization::zero_init();
                                                Held::constructor_3(
                                                    &raw mut __v,
                                                    __tmp_102,
                                                    (*__tmp_104),
                                                );
                                                __v
                                            })
                                        }
                                    };
                                    value = (*(*(((arrays)
                                        .subscript(&(key), || <Held>::default_constructed())
                                        .bind_lvalue())
                                    .as_ptr()
                                        as *mut Held))
                                        .ptr
                                        .offset((1) as isize))
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((value) == (if (hit != 0) { 10 } else { 7 })))
                            );
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: Map<i32, (i32, i32)> = Map::new();
                let _dtor_values = std::mem::DropGuard::new(&raw mut values, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    {
                        let mut __begin3: *const i32 = keys.as_ptr();
                        let mut __end3: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                        'loop_: for _ in Iterator::new(
                            (&mut __begin3).bind_lvalue(),
                            (&mut __end3).bind_lvalue_const(),
                        ) {
                            let mut k: i32 = (*__begin3);
                            (*(((values).subscript(&(k), || 0_i32).bind_lvalue()).as_ptr()
                                as *mut i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                let mut arrow: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_107: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    match ((&mut (*(*temporary!(
                        __tmp_107 = Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }))
                    ))
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    }))
                    .n as *mut i32),)
                    {
                        (__tmp_106,) => (values).try_emplace((keys[(0) as usize]), || (*__tmp_106)),
                    }
                };
                let mut nested: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_109: Option<Box<Nested>> = ZeroInitialization::zero_init());
                    match ((&mut (*(*temporary!(
                        __tmp_109 = Some(Box::new({
                            let mut __v: Nested = ZeroInitialization::zero_init();
                            Nested::constructor_1(&raw mut __v);
                            __v
                        }))
                    ))
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Nested as *mut Nested
                    }))
                    .inner
                    .n as *mut i32),)
                    {
                        (__tmp_108,) => (values).try_emplace((keys[(1) as usize]), || (*__tmp_108)),
                    }
                };
                let mut element: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_111: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    match ((&mut (*(*temporary!(
                        __tmp_111 = Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }))
                    ))
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    }))
                    .data[(index.postfix_inc()) as usize] as *mut i32),)
                    {
                        (__tmp_110,) => (values).try_emplace((keys[(2) as usize]), || (*__tmp_110)),
                    }
                };
                let mut get: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_113: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    match ((&mut (*(*(temporary!(
                        __tmp_113 = Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }))
                    )))
                    .as_deref_mut()
                    .map_or(::std::ptr::null_mut(), |v| v as *mut Temporary))
                    .n as *mut i32),)
                    {
                        (__tmp_112,) => (values).try_emplace((keys[(3) as usize]), || (*__tmp_112)),
                    }
                };
                let mut deref: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_115: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    match ((&mut (*(((*temporary!(
                        __tmp_115 = Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }))
                    ))
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    })
                    .bind_lvalue())
                    .as_ptr() as *mut Temporary))
                        .n as *mut i32),)
                    {
                        (__tmp_114,) => (values).try_emplace((keys[(4) as usize]), || (*__tmp_114)),
                    }
                };
                let mut indirect: (BidirectionalIterator<(i32, i32)>, bool) = {
                    temporary!(__tmp_117: Option<Box<Option<Box<Temporary>>>> = ZeroInitialization::zero_init());
                    match ((&mut (*(((*(((*temporary!(
                        __tmp_117 = Some(Box::new(Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }))))
                    ))
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Option<Box<Temporary>> as *mut Option<Box<Temporary>>
                    })
                    .bind_lvalue())
                    .as_ptr()
                        as *mut Option<Box<Temporary>>))
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const Temporary as *mut Temporary
                        })
                        .bind_lvalue())
                    .as_ptr() as *mut Temporary))
                        .n as *mut i32),)
                    {
                        (__tmp_116,) => (values).try_emplace((keys[(5) as usize]), || (*__tmp_116)),
                    }
                };
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (6)))
                        && ((index) == (1)))
                );
                assert!(
                    ((((((((*(((&raw const (*(&mut arrow
                        as *const (BidirectionalIterator<(i32, i32)>, bool)))
                        .1)
                        .bind_lvalue_const())
                    .as_ptr() as *mut bool)) as i32)
                        == (!(hit != 0) as i32))
                        && (((*(((&raw const (*(&mut nested
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut element
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut get
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut deref
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                        && (((*(((&raw const (*(&mut indirect
                            as *const (BidirectionalIterator<(i32, i32)>, bool)))
                            .1)
                            .bind_lvalue_const())
                        .as_ptr() as *mut bool)) as i32)
                            == (!(hit != 0) as i32)))
                );
                {
                    let mut __begin2: *const i32 = keys.as_ptr();
                    let mut __end2: *const i32 = keys.as_ptr().offset((6_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = (*__begin2);
                        assert!(
                            ((*(((values).subscript(&(k), || 0_i32).bind_lvalue()).as_ptr()
                                as *mut i32))
                                == (if (hit != 0) {
                                    42
                                } else {
                                    if ((k) == (2)) { 6 } else { 5 }
                                }))
                        );
                    }
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_references =
                                std::mem::DropGuard::new(&raw mut references, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                (references).try_emplace((key), || {
                                    let mut __v: Held = ZeroInitialization::zero_init();
                                    Held::constructor_2(&raw mut __v, LvalueRef::bind(&ordinary));
                                    __v
                                });
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_119: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                temporary!(__tmp_120: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                {
                                    match ((if (choose != 0) {
                                        (&mut (*(*temporary!(
                                            __tmp_119 = Some(Box::new({
                                                let mut __v: Temporary =
                                                    ZeroInitialization::zero_init();
                                                Temporary::constructor_1(&raw mut __v);
                                                __v
                                            }))
                                        ))
                                        .as_deref()
                                        .map_or(::std::ptr::null_mut(), |v| {
                                            v as *const Temporary as *mut Temporary
                                        }))
                                        .n as *mut i32)
                                    } else {
                                        (&mut (*(*temporary!(
                                            __tmp_120 = Some(Box::new({
                                                let mut __v: Temporary =
                                                    ZeroInitialization::zero_init();
                                                Temporary::constructor_1(&raw mut __v);
                                                __v
                                            }))
                                        ))
                                        .as_deref()
                                        .map_or(::std::ptr::null_mut(), |v| {
                                            v as *const Temporary as *mut Temporary
                                        }))
                                        .data
                                            [(index.postfix_inc()) as usize]
                                            as *mut i32)
                                    } as *mut i32),)
                                    {
                                        (__tmp_118,) => (references).try_emplace((key), || {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_118),
                                            );
                                            __v
                                        }),
                                    };
                                    value = (*(*(((references)
                                        .subscript(&(key), || <Held>::default_constructed())
                                        .bind_lvalue())
                                    .as_ptr()
                                        as *mut Held))
                                        .ptr)
                                }
                            };
                            assert!(
                                (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 })))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let mut owners: Map<i32, (i32, Held)> = Map::new();
                            let _dtor_owners =
                                std::mem::DropGuard::new(&raw mut owners, |__p| unsafe {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                                });
                            {
                                temporary!(__tmp_122: Owner = ZeroInitialization::zero_init());
                                {
                                    match ((((Owner::value(LvalueRef::bind(
                                        &mut (*(temporary!(
                                            __tmp_122,
                                            Owner::constructor_1(&raw mut __tmp_122)
                                        ))),
                                    )))
                                    .as_ptr()
                                        as *const i32)
                                        as *const i32),)
                                    {
                                        (__tmp_121,) => (owners).try_emplace((key), || {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_121),
                                            );
                                            __v
                                        }),
                                    };
                                    value = (*(*(((owners)
                                        .subscript(&(key), || <Held>::default_constructed())
                                        .bind_lvalue())
                                    .as_ptr()
                                        as *mut Held))
                                        .ptr)
                                }
                            };
                            assert!(((value) == (5)));
                        }
                        choose.prefix_inc();
                    }
                }
            }
            hit.prefix_inc();
        }
    }
    let mut move_only: Map<i32, (i32, (Option<Box<Noncopy>>, i32))> = Map::new();
    let _dtor_move_only = std::mem::DropGuard::new(&raw mut move_only, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut move_new: (
        BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
        bool,
    ) = {
        temporary!(__tmp_124: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
        temporary!(__tmp_126: i32 = ZeroInitialization::zero_init());
        match (
            (temporary!(__tmp_124 = Some(Box::new(<Noncopy>::default())))
                as *mut Option<Box<Noncopy>>),
            (temporary!(__tmp_126 = 7) as *mut i32),
        ) {
            (__tmp_123, __tmp_125) => {
                (move_only).try_emplace((key), || (((*__tmp_123).take()), (cpp_move!(__tmp_125))))
            }
        }
    };
    let mut move_hit: (
        BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
        bool,
    ) = {
        temporary!(__tmp_128: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
        temporary!(__tmp_130: i32 = ZeroInitialization::zero_init());
        match (
            (temporary!(__tmp_128 = Some(Box::new(<Noncopy>::default())))
                as *mut Option<Box<Noncopy>>),
            (temporary!(__tmp_130 = 9) as *mut i32),
        ) {
            (__tmp_127, __tmp_129) => {
                (move_only).try_emplace((key), || (((*__tmp_127).take()), (cpp_move!(__tmp_129))))
            }
        }
    };
    assert!(
        ((*(((&raw const (*(&mut move_new
            as *const (
                BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                bool
            )))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && (!(*(((&raw const (*(&mut move_hit
                as *const (
                    BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                    bool
                )))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
    );
    assert!(
        ((((*(*(((&raw const (*(&mut (*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut move_new
                as *const (
                    BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                    bool
                )))
                .0)
                .bind_lvalue_const())
            .as_ptr()
                as *mut BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>)))
                .bind_lvalue_const()
        )
        .as_ptr()
            as *const (i32, (Option<Box<Noncopy>>, i32))))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut (Option<Box<Noncopy>>, i32)))
            as *const (Option<Box<Noncopy>>, i32)))
            .0)
            .bind_lvalue_const())
        .as_ptr() as *mut Option<Box<Noncopy>>))
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Noncopy
                as *mut Noncopy))
        .n) == (5))
            && ((*(((&raw const (*(&mut (*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut move_hit
                    as *const (
                        BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                        bool
                    )))
                    .0)
                    .bind_lvalue_const())
                .as_ptr()
                    as *mut BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>)))
                    .bind_lvalue_const()
            )
            .as_ptr()
                as *const (i32, (Option<Box<Noncopy>>, i32))))
                .1)
                .bind_lvalue_const())
            .as_ptr()
                as *mut (Option<Box<Noncopy>>, i32)))
                as *const (Option<Box<Noncopy>>, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (7)))
    );
    let mut strings: Map<i32, (i32, Vec<libc::c_char>)> = Map::new();
    let _dtor_strings = std::mem::DropGuard::new(&raw mut strings, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"value".as_ptr()),
        (0..)
            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = std::mem::DropGuard::new(&raw mut text, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    (strings).try_emplace((key), || {
        std::slice::from_raw_parts(
            (c"original".as_ptr()),
            (0..)
                .take_while(|&i| *(c"original".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec()
    });
    let mut string_hit: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = match (({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
        &mut text
    }
        as *mut Vec<libc::c_char>),)
    {
        (__tmp_131,) => (strings).try_emplace((key), || {
            let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
            (&raw mut __v).write(std::mem::replace(&mut (*__tmp_131), vec![0]));
            __v
        }),
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (3))
            && (!(*(((&raw const (*(&mut string_hit
                as *const (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
            && ((text) == {
                std::slice::from_raw_parts(
                    (c"value".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
    );
    key.prefix_inc();
    let mut string_new: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = match (({
        (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
        &mut text
    }
        as *mut Vec<libc::c_char>),)
    {
        (__tmp_132,) => (strings).try_emplace((key), || {
            let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
            (&raw mut __v).write(std::mem::replace(&mut (*__tmp_132), vec![0]));
            __v
        }),
    };
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (4))
            && (*(((&raw const (*(&mut string_new
                as *const (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut string_new
                    as *const (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr()
                    as *mut BidirectionalIterator<(i32, Vec<libc::c_char>)>)))
                    .bind_lvalue_const()
            )
            .as_ptr() as *const (i32, Vec<libc::c_char>)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Vec<libc::c_char>))
                == {
                    std::slice::from_raw_parts(
                        (c"value".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const made_0);
    std::cell::LazyCell::force(&*&raw const visits_1);
    std::cell::LazyCell::force(&*&raw const temporary_calls_4);
    std::cell::LazyCell::force(&*&raw const global_values_7);
    std::cell::LazyCell::force(&*&raw const global_key_8);
    std::cell::LazyCell::force(&*&raw const conditional_key_9);
    std::cell::LazyCell::force(&*&raw const owned_key_10);
    std::cell::LazyCell::force(&*&raw const global_a_11);
    std::cell::LazyCell::force(&*&raw const global_b_12);
    std::cell::LazyCell::force(&*&raw const global_choose_13);
    std::cell::LazyCell::force(&*&raw const global_temporary_14);
    std::cell::LazyCell::force(&*&raw const global_conditional_15);
    std::cell::LazyCell::force(&*&raw const global_owned_16);
}

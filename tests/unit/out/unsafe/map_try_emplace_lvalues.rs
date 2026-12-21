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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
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
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = (_a0.as_ptr() as *mut Owner);
        (&raw mut (*this).ptr).write(((*_a0).ptr).take());
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
            let __static: Map<i32, (i32, i32)> = {
                let mut __v: Map<i32, (i32, i32)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(Map::new());
                __v
            };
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
            {
                let mut __v: (BidirectionalIterator<(i32, i32)>, bool) =
                    ZeroInitialization::zero_init();
                match ((&mut (*temporary!(__tmp_1 = make_temporary_5())).n as *mut i32),) {
                    (__tmp_0,) => (&raw mut __v).write(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7))
                            .try_emplace(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_8)),
                                || (*__tmp_0),
                            ),
                    ),
                };
                __v
            }
        }
    });
pub static mut global_conditional_15: std::cell::LazyCell<(
    BidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: (BidirectionalIterator<(i32, i32)>, bool) = ZeroInitialization::zero_init();
        match (
            (if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_13)) {
                (&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)).prefix_inc())
                    as *mut i32)
            } else {
                (&mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)).prefix_inc())
                    as *mut i32)
            } as *mut i32),
        ) {
            (__tmp_2,) => (&raw mut __v).write(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7)).try_emplace(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_9)),
                    || (*__tmp_2),
                ),
            ),
        };
        __v
    }
});
pub static mut global_owned_16: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_4: Option<Box<Temporary>> = ZeroInitialization::zero_init());
            {
                let mut __v: (BidirectionalIterator<(i32, i32)>, bool) =
                    ZeroInitialization::zero_init();
                match ((&mut (*(*temporary!(
                    __tmp_4,
                    (&raw mut __tmp_4).write(Some(Box::new({
                        let mut __v: Temporary = ZeroInitialization::zero_init();
                        Temporary::constructor_1(&raw mut __v);
                        __v
                    })))
                ))
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const Temporary as *mut Temporary
                }))
                .n as *mut i32),)
                {
                    (__tmp_3,) => (&raw mut __v).write(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7))
                            .try_emplace(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut owned_key_10)),
                                || (*__tmp_3),
                            ),
                    ),
                };
                __v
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
    {
        temporary!(__tmp_5: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_14)).1)
                && (((*(*temporary!(
                    __tmp_5,
                    (&raw mut __tmp_5).write(
                        Indirection::indirection(
                            (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut global_temporary_14
                            ))
                            .0)
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                )))
                .1) == (5)))
        )
    };
    {
        temporary!(__tmp_6: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_16)).1)
                && (((*(*temporary!(
                    __tmp_6,
                    (&raw mut __tmp_6).write(
                        Indirection::indirection(
                            (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut global_owned_16
                            ))
                            .0)
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                )))
                .1) == (5)))
        )
    };
    {
        temporary!(__tmp_7: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            (((((*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_15)).1)
                && (((*(*temporary!(
                    __tmp_7,
                    (&raw mut __tmp_7).write(
                        Indirection::indirection(
                            (&mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut global_conditional_15
                            ))
                            .0)
                                .bind_lvalue_const()
                        )
                        .as_ptr()
                    )
                )))
                .1) == (1)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)) == (0)))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)) == (1)))
        )
    };
    object!(m, (Map<i32, (i32, Item)>), |m| (m).write(Map::new()));
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            match ((temporary!(__tmp_9 = 3) as *mut i32),) {
                (__tmp_8,) => (&raw mut __v).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(&mut counter), (*__tmp_8));
                    __v
                })),
            };
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) = 0;
    object!(hit, ((BidirectionalIterator<(i32, Item)>, bool)), |hit| {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        match (
            (((receiver_2(LvalueRef::bind(&mut m))).as_ptr() as *mut Map<i32, (i32, Item)>)
                as *mut Map<i32, (i32, Item)>),
            ({
                let __tmp_12 = ((place_3(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32);
                (*__tmp_12).prefix_inc();
                __tmp_12
            } as *mut i32),
            (temporary!(__tmp_14 = 2) as *mut i32),
        ) {
            (__tmp_10, __tmp_11, __tmp_13) => (hit).write((*__tmp_10).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_11), (*__tmp_13));
                __v
            })),
        }
    });
    assert!(
        (((((counter) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (2)))
            && (!((hit).1)))
    );
    key.prefix_inc();
    object!(
        inserted,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |inserted| {
            temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
            match (
                ({
                    let __tmp_16 = &mut counter;
                    (*__tmp_16).prefix_inc();
                    __tmp_16
                } as *mut i32),
                (temporary!(__tmp_18 = 2) as *mut i32),
            ) {
                (__tmp_15, __tmp_17) => (inserted).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_15), (*__tmp_17));
                    __v
                })),
            }
        }
    );
    assert!(
        ((((counter) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && ((inserted).1))
    );
    object!(
        assigned,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |assigned| {
            temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
            match (
                (match ({ 9 }, (&mut counter as *mut i32)) {
                    (__tmp_21, __tmp_20) => {
                        __tmp_20.write(__tmp_21);
                        __tmp_20
                    }
                } as *mut i32),
                (temporary!(__tmp_23 = 2) as *mut i32),
            ) {
                (__tmp_19, __tmp_22) => (assigned).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_19), (*__tmp_22));
                    __v
                })),
            }
        }
    );
    assert!(
        ((((counter) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (!((assigned).1)))
    );
    key.prefix_inc();
    object!(
        compound,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |compound| {
            temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
            match (
                (match ({ 4 }, (&mut counter as *mut i32)) {
                    (__tmp_26, __tmp_25) => {
                        __tmp_25.write((*__tmp_25) + __tmp_26);
                        __tmp_25
                    }
                } as *mut i32),
                (temporary!(__tmp_28 = 2) as *mut i32),
            ) {
                (__tmp_24, __tmp_27) => (compound).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_24), (*__tmp_27));
                    __v
                })),
            }
        }
    );
    assert!(
        ((((counter) == (15))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (2)))
            && ((compound).1))
    );
    {
        temporary!(__tmp_29: *mut (i32, Item) = ZeroInitialization::zero_init());
        temporary!(__tmp_30: *mut (i32, Item) = ZeroInitialization::zero_init());
        assert!(
            ((((*(*temporary!(
                __tmp_29,
                (&raw mut __tmp_29).write(
                    Indirection::indirection((&mut (inserted).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1
            .value)
                == (7))
                && (((*(*temporary!(
                    __tmp_30,
                    (&raw mut __tmp_30).write(
                        Indirection::indirection((&mut (compound).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1
                .value)
                    == (15)))
        )
    };
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    key.prefix_inc();
    {
        temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            match (
                ({
                    let __tmp_32 = &mut array[(index.postfix_inc()) as usize];
                    (*__tmp_32).prefix_inc();
                    __tmp_32
                } as *mut i32),
                (temporary!(__tmp_34 = 3) as *mut i32),
            ) {
                (__tmp_31, __tmp_33) => (&raw mut __v).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_31), (*__tmp_33));
                    __v
                })),
            };
        }
    };
    assert!(
        ((((index) == (1)) && ((array[(0) as usize]) == (4)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (3)))
    );
    key.prefix_inc();
    {
        temporary!(__tmp_39: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            match (
                (match (
                    { 5 },
                    (&mut array[(index.postfix_inc()) as usize] as *mut i32),
                ) {
                    (__tmp_37, __tmp_36) => {
                        __tmp_36.write(__tmp_37);
                        __tmp_36
                    }
                } as *mut i32),
                (temporary!(__tmp_39 = 3) as *mut i32),
            ) {
                (__tmp_35, __tmp_38) => (&raw mut __v).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_35), (*__tmp_38));
                    __v
                })),
            };
        }
    };
    assert!(
        ((((index) == (2)) && ((array[(1) as usize]) == (8)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_44: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            match (
                (match ({ ((counter) + (1)) }, (&mut counter as *mut i32)) {
                    (__tmp_42, __tmp_41) => {
                        __tmp_41.write(__tmp_42);
                        __tmp_41
                    }
                } as *mut i32),
                (temporary!(__tmp_44 = 3) as *mut i32),
            ) {
                (__tmp_40, __tmp_43) => (&raw mut __v).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_40), (*__tmp_43));
                    __v
                })),
            };
        }
    };
    assert!(
        (((counter) == (16)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut choose: bool = false;
    {
        temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            match (
                (if choose {
                    (&mut (*a.prefix_inc()) as *mut i32)
                } else {
                    (&mut (*b.prefix_inc()) as *mut i32)
                } as *mut i32),
                (temporary!(__tmp_47 = 3) as *mut i32),
            ) {
                (__tmp_45, __tmp_46) => (&raw mut __v).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_45), (*__tmp_46));
                    __v
                })),
            };
        }
    };
    assert!(
        ((((a) == (0)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    choose = true;
    {
        temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            match (
                (if choose {
                    (&mut (*a.prefix_inc()) as *mut i32)
                } else {
                    (&mut (*b.prefix_inc()) as *mut i32)
                } as *mut i32),
                (temporary!(__tmp_50 = 3) as *mut i32),
            ) {
                (__tmp_48, __tmp_49) => (&raw mut __v).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_48), (*__tmp_49));
                    __v
                })),
            };
        }
    };
    assert!(
        ((((a) == (1)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    {
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            match (
                ({
                    counter.postfix_inc();
                    &mut counter
                } as *mut i32),
                (temporary!(__tmp_53 = 3) as *mut i32),
            ) {
                (__tmp_51, __tmp_52) => (&raw mut __v).write((m).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_51), (*__tmp_52));
                    __v
                })),
            };
        }
    };
    assert!(
        (((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4)))
    );
    object!(unsigned_map, (Map<i32, (i32, u32)>), |unsigned_map| {
        (unsigned_map).write(Map::new())
    });
    let mut n: u32 = !0_u32;
    object!(
        wrapped,
        ((BidirectionalIterator<(i32, u32)>, bool)),
        |wrapped| match ((match ({ 1_u32 }, (&mut n as *mut u32)) {
            (__tmp_56, __tmp_55) => {
                __tmp_55.write((*__tmp_55).wrapping_add(__tmp_56));
                __tmp_55
            }
        } as *mut u32),)
        {
            (__tmp_54,) => {
                (wrapped).write((unsigned_map).try_emplace((key), || (*__tmp_54)))
            }
        }
    );
    {
        temporary!(__tmp_57: *mut (i32, u32) = ZeroInitialization::zero_init());
        assert!(
            (((n) == (0_u32))
                && (((*(*temporary!(
                    __tmp_57,
                    (&raw mut __tmp_57).write(
                        Indirection::indirection((&mut (wrapped).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1) == (0_u32)))
        )
    };
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    key.prefix_inc();
    object!(
        narrowed,
        ((BidirectionalIterator<(i32, u32)>, bool)),
        |narrowed| match ((match (
            { 2 },
            (&mut bytes[(index.postfix_inc()) as usize] as *mut u8)
        ) {
            (__tmp_60, __tmp_59) => {
                __tmp_59.write((((*__tmp_59) as i32) + __tmp_60) as u8);
                __tmp_59
            }
        } as *mut u8),)
        {
            (__tmp_58,) => {
                (narrowed).write((unsigned_map).try_emplace((key), || ((*__tmp_58) as u32)))
            }
        }
    );
    {
        temporary!(__tmp_61: *mut (i32, u32) = ZeroInitialization::zero_init());
        assert!(
            ((((index) == (1)) && ((bytes[(0) as usize] as i32) == (1)))
                && (((*(*temporary!(
                    __tmp_61,
                    (&raw mut __tmp_61).write(
                        Indirection::indirection((&mut (narrowed).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1) == (1_u32)))
        )
    };
    object!(changed, (Map<i32, (i32, i32)>), |changed| (changed)
        .write(Map::new()));
    (*(changed).subscript(&(key), || 0_i32)) = 10;
    let mut effects: i32 = 0;
    object!(
        erased,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |erased| match (({
            (changed).erase_key(&(key));
            {
                let __tmp_63 = &mut effects;
                (*__tmp_63).prefix_inc();
                __tmp_63
            }
        } as *mut i32),)
        {
            (__tmp_62,) => {
                (erased).write((changed).try_emplace((key), || (*__tmp_62)))
            }
        }
    );
    {
        temporary!(__tmp_64: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((((effects) == (1)) && ((erased).1))
                && (((*(*temporary!(
                    __tmp_64,
                    (&raw mut __tmp_64).write(
                        Indirection::indirection((&mut (erased).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1) == (1)))
        )
    };
    object!(
        updated,
        ((BidirectionalIterator<(i32, i32)>, bool)),
        |updated| match (({
            (*(changed).subscript(&(key), || 0_i32)).prefix_inc();
            {
                let __tmp_66 = &mut effects;
                (*__tmp_66).prefix_inc();
                __tmp_66
            }
        } as *mut i32),)
        {
            (__tmp_65,) => {
                (updated).write((changed).try_emplace((key), || (*__tmp_65)))
            }
        }
    );
    {
        temporary!(__tmp_67: *mut (i32, i32) = ZeroInitialization::zero_init());
        assert!(
            ((((effects) == (2)) && (!((updated).1)))
                && (((*(*temporary!(
                    __tmp_67,
                    (&raw mut __tmp_67).write(
                        Indirection::indirection((&mut (updated).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1) == (2)))
        )
    };
    object!(pointers, (Map<i32, (i32, *mut i32)>), |pointers| (pointers)
        .write(Map::new()));
    let mut p: *mut i32 = array.as_mut_ptr();
    object!(
        pointer,
        ((BidirectionalIterator<(i32, *mut i32)>, bool)),
        |pointer| match ((match ({ 1 }, (&mut p as *mut *mut i32)) {
            (__tmp_70, __tmp_69) => {
                __tmp_69.write((*__tmp_69).offset((__tmp_70 as isize)));
                __tmp_69
            }
        } as *mut *mut i32),)
        {
            (__tmp_68,) => {
                (pointer).write((pointers).try_emplace((key), || (*__tmp_68)))
            }
        }
    );
    {
        temporary!(__tmp_71: *mut (i32, *mut i32) = ZeroInitialization::zero_init());
        assert!(
            (((p) == (array.as_mut_ptr().offset((1) as isize)))
                && (((*(*temporary!(
                    __tmp_71,
                    (&raw mut __tmp_71).write(
                        Indirection::indirection((&mut (pointer).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1) == (p)))
        )
    };
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                object!(values, (Map<i32, (i32, i32)>), |values| (values)
                    .write(Map::new()));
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
                            (*(values).subscript(&(k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let mut nested: i32 = 0;
                object!(
                    r0,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |r0| match (({
                        let __tmp_73 = &mut moved;
                        (*__tmp_73).prefix_inc();
                        __tmp_73
                    } as *mut i32),)
                    {
                        (__tmp_72,) => {
                            (r0).write((values).try_emplace((keys[(0) as usize]), || (*__tmp_72)))
                        }
                    }
                );
                object!(
                    r1,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |r1| match (({
                        let __tmp_75 = &mut forwarded;
                        (*__tmp_75).prefix_inc();
                        __tmp_75
                    } as *mut i32),)
                    {
                        (__tmp_74,) => {
                            (r1).write((values).try_emplace((keys[(1) as usize]), || (*__tmp_74)))
                        }
                    }
                );
                object!(
                    r2,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |r2| match (({
                        let __tmp_77 = &mut xvalue;
                        (*__tmp_77).prefix_inc();
                        __tmp_77
                    } as *mut i32),)
                    {
                        (__tmp_76,) => {
                            (r2).write((values).try_emplace((keys[(2) as usize]), || (*__tmp_76)))
                        }
                    }
                );
                object!(
                    r3,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |r3| match (({
                        let __tmp_79 = &mut lvalue;
                        (*__tmp_79).prefix_inc();
                        __tmp_79
                    } as *mut i32),)
                    {
                        (__tmp_78,) => {
                            (r3).write((values).try_emplace((keys[(3) as usize]), || (*__tmp_78)))
                        }
                    }
                );
                object!(
                    r4,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |r4| match ((match ({ 5 }, (&mut assigned as *mut i32)) {
                        (__tmp_82, __tmp_81) => {
                            __tmp_81.write(__tmp_82);
                            __tmp_81
                        }
                    } as *mut i32),)
                    {
                        (__tmp_80,) => {
                            (r4).write((values).try_emplace((keys[(4) as usize]), || (*__tmp_80)))
                        }
                    }
                );
                object!(
                    r5,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |r5| match ((match ({ 1 }, (&mut nested as *mut i32)) {
                        (__tmp_85, __tmp_84) => {
                            __tmp_84.write((*__tmp_84) + __tmp_85);
                            __tmp_84
                        }
                    } as *mut i32),)
                    {
                        (__tmp_83,) => {
                            (r5).write((values).try_emplace((keys[(5) as usize]), || (*__tmp_83)))
                        }
                    }
                );
                assert!(
                    (((((((moved) == (1)) && ((forwarded) == (1))) && ((xvalue) == (1)))
                        && ((lvalue) == (1)))
                        && ((assigned) == (5)))
                        && ((nested) == (1)))
                );
                assert!(
                    (((((((((r0).1) as i32) == (!(hit != 0) as i32))
                        && ((((r1).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r2).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r3).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r4).1) as i32) == (!(hit != 0) as i32)))
                        && ((((r5).1) as i32) == (!(hit != 0) as i32)))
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
                            ((*(values).subscript(&(k), || 0_i32))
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
                            object!(selected, (Map<i32, (i32, Item)>), |selected| (selected)
                                .write(Map::new()));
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
                                        (*(selected)
                                            .subscript(&(k), || <Item>::default_constructed()))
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
                            object!(
                                prefix,
                                ((BidirectionalIterator<(i32, Item)>, bool)),
                                |prefix| {
                                    temporary!(__tmp_88: i32 = ZeroInitialization::zero_init());
                                    match (
                                        (if (choose != 0) {
                                            (&mut (*a.prefix_inc()) as *mut i32)
                                        } else {
                                            (&mut (*b.prefix_inc()) as *mut i32)
                                        } as *mut i32),
                                        (temporary!(__tmp_88 = 2) as *mut i32),
                                    ) {
                                        (__tmp_86, __tmp_87) => (prefix).write(
                                            (selected).try_emplace((keys[(0) as usize]), || {
                                                let mut __v: Item = ZeroInitialization::zero_init();
                                                Item::constructor_2(
                                                    &raw mut __v,
                                                    LvalueRef::bind(__tmp_86),
                                                    (*__tmp_87),
                                                );
                                                __v
                                            }),
                                        ),
                                    }
                                }
                            );
                            object!(
                                assignment,
                                ((BidirectionalIterator<(i32, Item)>, bool)),
                                |assignment| {
                                    temporary!(__tmp_95: i32 = ZeroInitialization::zero_init());
                                    match (
                                        (if (choose != 0) {
                                            (&mut (*(match ({ 5 }, (&mut c as *mut i32)) {
                                                (__tmp_91, __tmp_90) => {
                                                    __tmp_90.write(__tmp_91);
                                                    __tmp_90
                                                }
                                            }))
                                                as *mut i32)
                                        } else {
                                            (&mut (*(match ({ 6 }, (&mut d as *mut i32)) {
                                                (__tmp_93, __tmp_92) => {
                                                    __tmp_92.write(__tmp_93);
                                                    __tmp_92
                                                }
                                            }))
                                                as *mut i32)
                                        } as *mut i32),
                                        (temporary!(__tmp_95 = 2) as *mut i32),
                                    ) {
                                        (__tmp_89, __tmp_94) => (assignment).write(
                                            (selected).try_emplace((keys[(1) as usize]), || {
                                                let mut __v: Item = ZeroInitialization::zero_init();
                                                Item::constructor_2(
                                                    &raw mut __v,
                                                    LvalueRef::bind(__tmp_89),
                                                    (*__tmp_94),
                                                );
                                                __v
                                            }),
                                        ),
                                    }
                                }
                            );
                            object!(
                                compound,
                                ((BidirectionalIterator<(i32, Item)>, bool)),
                                |compound| {
                                    temporary!(__tmp_102: i32 = ZeroInitialization::zero_init());
                                    match (
                                        (if (choose != 0) {
                                            (&mut (*(match ({ 1 }, (&mut e as *mut i32)) {
                                                (__tmp_98, __tmp_97) => {
                                                    __tmp_97.write((*__tmp_97) + __tmp_98);
                                                    __tmp_97
                                                }
                                            }))
                                                as *mut i32)
                                        } else {
                                            (&mut (*(match ({ 2 }, (&mut f as *mut i32)) {
                                                (__tmp_100, __tmp_99) => {
                                                    __tmp_99.write((*__tmp_99) + __tmp_100);
                                                    __tmp_99
                                                }
                                            }))
                                                as *mut i32)
                                        } as *mut i32),
                                        (temporary!(__tmp_102 = 2) as *mut i32),
                                    ) {
                                        (__tmp_96, __tmp_101) => (compound).write(
                                            (selected).try_emplace((keys[(2) as usize]), || {
                                                let mut __v: Item = ZeroInitialization::zero_init();
                                                Item::constructor_2(
                                                    &raw mut __v,
                                                    LvalueRef::bind(__tmp_96),
                                                    (*__tmp_101),
                                                );
                                                __v
                                            }),
                                        ),
                                    }
                                }
                            );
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
                                ((((((prefix).1) as i32) == (!(hit != 0) as i32))
                                    && ((((assignment).1) as i32) == (!(hit != 0) as i32)))
                                    && ((((compound).1) as i32) == (!(hit != 0) as i32)))
                            );
                            {
                                temporary!(__tmp_103: *mut (i32, Item) = ZeroInitialization::zero_init());
                                assert!(
                                    (((*(*temporary!(
                                        __tmp_103,
                                        (&raw mut __tmp_103).write(
                                            Indirection::indirection(
                                                (&mut (prefix).0).bind_lvalue_const()
                                            )
                                            .as_ptr()
                                        )
                                    )))
                                    .1
                                    .value)
                                        == (if (hit != 0) { 42 } else { 3 }))
                                )
                            };
                            {
                                temporary!(__tmp_104: *mut (i32, Item) = ZeroInitialization::zero_init());
                                assert!(
                                    (((*(*temporary!(
                                        __tmp_104,
                                        (&raw mut __tmp_104).write(
                                            Indirection::indirection(
                                                (&mut (assignment).0).bind_lvalue_const()
                                            )
                                            .as_ptr()
                                        )
                                    )))
                                    .1
                                    .value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 7 } else { 8 }
                                        }))
                                )
                            };
                            {
                                temporary!(__tmp_105: *mut (i32, Item) = ZeroInitialization::zero_init());
                                assert!(
                                    (((*(*temporary!(
                                        __tmp_105,
                                        (&raw mut __tmp_105).write(
                                            Indirection::indirection(
                                                (&mut (compound).0).bind_lvalue_const()
                                            )
                                            .as_ptr()
                                        )
                                    )))
                                    .1
                                    .value)
                                        == (if (hit != 0) {
                                            42
                                        } else {
                                            if (choose != 0) { 3 } else { 4 }
                                        }))
                                )
                            };
                        }
                        choose.prefix_inc();
                    }
                }
                object!(values, (Map<i32, (i32, i32)>), |values| (values)
                    .write(Map::new()));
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
                            (*(values).subscript(&(k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                object!(
                    member,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |member| {
                        temporary!(__tmp_107: Temporary = ZeroInitialization::zero_init());
                        match ((&mut (*temporary!(__tmp_107 = make_temporary_5())).n as *mut i32),)
                        {
                            (__tmp_106,) => (member)
                                .write((values).try_emplace((keys[(0) as usize]), || (*__tmp_106))),
                        }
                    }
                );
                object!(
                    nested,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |nested| match ((&mut make_nested_6().inner.n as *mut i32),) {
                        (__tmp_108,) => {
                            (nested)
                                .write((values).try_emplace((keys[(1) as usize]), || (*__tmp_108)))
                        }
                    }
                );
                object!(
                    element,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |element| {
                        temporary!(__tmp_110: Temporary = ZeroInitialization::zero_init());
                        match ((&mut (*(temporary!(__tmp_110 = make_temporary_5()))).data
                            [(index.postfix_inc()) as usize]
                            as *mut i32),)
                        {
                            (__tmp_109,) => (element)
                                .write((values).try_emplace((keys[(2) as usize]), || (*__tmp_109))),
                        }
                    }
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (3)))
                        && ((index) == (1)))
                );
                assert!(
                    ((((((member).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32)))
                        && ((((element).1) as i32) == (!(hit != 0) as i32)))
                );
                {
                    temporary!(__tmp_111: *mut (i32, i32) = ZeroInitialization::zero_init());
                    temporary!(__tmp_112: *mut (i32, i32) = ZeroInitialization::zero_init());
                    temporary!(__tmp_113: *mut (i32, i32) = ZeroInitialization::zero_init());
                    assert!(
                        (((((*(*temporary!(
                            __tmp_111,
                            (&raw mut __tmp_111).write(
                                Indirection::indirection((&mut (member).0).bind_lvalue_const())
                                    .as_ptr()
                            )
                        )))
                        .1) == (if (hit != 0) { 42 } else { 5 }))
                            && (((*(*temporary!(
                                __tmp_112,
                                (&raw mut __tmp_112).write(
                                    Indirection::indirection((&mut (nested).0).bind_lvalue_const())
                                        .as_ptr()
                                )
                            )))
                            .1) == (if (hit != 0) { 42 } else { 5 })))
                            && (((*(*temporary!(
                                __tmp_113,
                                (&raw mut __tmp_113).write(
                                    Indirection::indirection(
                                        (&mut (element).0).bind_lvalue_const()
                                    )
                                    .as_ptr()
                                )
                            )))
                            .1) == (if (hit != 0) { 42 } else { 6 })))
                    )
                };
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            object!(references, (Map<i32, (i32, Held)>), |references| {
                                (references).write(Map::new())
                            });
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                        ZeroInitialization::zero_init();
                                    (&raw mut __v).write((references).try_emplace((key), || {
                                        let mut __v: Held = ZeroInitialization::zero_init();
                                        Held::constructor_2(
                                            &raw mut __v,
                                            LvalueRef::bind(&ordinary),
                                        );
                                        __v
                                    }));
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_115: Temporary = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        match ((if (choose != 0) {
                                            (&mut make_nested_6().inner.n as *mut i32)
                                        } else {
                                            (&mut (*(temporary!(__tmp_115 = make_temporary_5())))
                                                .data
                                                [(index.postfix_inc()) as usize]
                                                as *mut i32)
                                        }
                                            as *mut i32),)
                                        {
                                            (__tmp_114,) => (&raw mut __v).write(
                                                (references).try_emplace((key), || {
                                                    let mut __v: Held =
                                                        ZeroInitialization::zero_init();
                                                    Held::constructor_2(
                                                        &raw mut __v,
                                                        LvalueRef::bind(__tmp_114),
                                                    );
                                                    __v
                                                }),
                                            ),
                                        };
                                    };
                                    value = (*(*(references)
                                        .subscript(&(key), || <Held>::default_constructed()))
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
                            object!(arrays, (Map<i32, (i32, Held)>), |arrays| (arrays)
                                .write(Map::new()));
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                {
                                    temporary!(__tmp_117: i32 = ZeroInitialization::zero_init());
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        match ((temporary!(__tmp_117 = 0) as *mut i32),) {
                                            (__tmp_116,) => (&raw mut __v).write(
                                                (arrays).try_emplace((key), || {
                                                    let mut __v: Held =
                                                        ZeroInitialization::zero_init();
                                                    Held::constructor_3(
                                                        &raw mut __v,
                                                        &ordinary_array,
                                                        (*__tmp_116),
                                                    );
                                                    __v
                                                }),
                                            ),
                                        };
                                    }
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            {
                                temporary!(__tmp_119: Temporary = ZeroInitialization::zero_init());
                                temporary!(__tmp_121: i32 = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        match (
                                            (if (choose != 0) {
                                                (&mut make_nested_6().inner.data as *mut [i32; 2])
                                            } else {
                                                (&mut (*temporary!(__tmp_119 = make_temporary_5()))
                                                    .data
                                                    as *mut [i32; 2])
                                            }
                                                as *mut [i32; 2]),
                                            (temporary!(__tmp_121 = 0) as *mut i32),
                                        ) {
                                            (__tmp_118, __tmp_120) => (&raw mut __v).write(
                                                (arrays).try_emplace((key), || {
                                                    let mut __v: Held =
                                                        ZeroInitialization::zero_init();
                                                    Held::constructor_3(
                                                        &raw mut __v,
                                                        __tmp_118,
                                                        (*__tmp_120),
                                                    );
                                                    __v
                                                }),
                                            ),
                                        };
                                    };
                                    value = (*(*(arrays)
                                        .subscript(&(key), || <Held>::default_constructed()))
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
                object!(values, (Map<i32, (i32, i32)>), |values| (values)
                    .write(Map::new()));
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
                            (*(values).subscript(&(k), || 0_i32)) = 42;
                        }
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                object!(
                    arrow,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |arrow| {
                        temporary!(__tmp_123: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                        match ((&mut (*(*temporary!(
                            __tmp_123,
                            (&raw mut __tmp_123).write(Some(Box::new({
                                let mut __v: Temporary = ZeroInitialization::zero_init();
                                Temporary::constructor_1(&raw mut __v);
                                __v
                            })))
                        ))
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const Temporary as *mut Temporary
                        }))
                        .n as *mut i32),)
                        {
                            (__tmp_122,) => (arrow)
                                .write((values).try_emplace((keys[(0) as usize]), || (*__tmp_122))),
                        }
                    }
                );
                object!(
                    nested,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |nested| {
                        temporary!(__tmp_125: Option<Box<Nested>> = ZeroInitialization::zero_init());
                        match ((&mut (*(*temporary!(
                            __tmp_125,
                            (&raw mut __tmp_125).write(Some(Box::new({
                                let mut __v: Nested = ZeroInitialization::zero_init();
                                Nested::constructor_1(&raw mut __v);
                                __v
                            })))
                        ))
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const Nested as *mut Nested
                        }))
                        .inner
                        .n as *mut i32),)
                        {
                            (__tmp_124,) => (nested)
                                .write((values).try_emplace((keys[(1) as usize]), || (*__tmp_124))),
                        }
                    }
                );
                object!(
                    element,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |element| {
                        temporary!(__tmp_127: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                        match ((&mut (*(*temporary!(
                            __tmp_127,
                            (&raw mut __tmp_127).write(Some(Box::new({
                                let mut __v: Temporary = ZeroInitialization::zero_init();
                                Temporary::constructor_1(&raw mut __v);
                                __v
                            })))
                        ))
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const Temporary as *mut Temporary
                        }))
                        .data[(index.postfix_inc()) as usize]
                            as *mut i32),)
                        {
                            (__tmp_126,) => (element)
                                .write((values).try_emplace((keys[(2) as usize]), || (*__tmp_126))),
                        }
                    }
                );
                object!(get, ((BidirectionalIterator<(i32, i32)>, bool)), |get| {
                    temporary!(__tmp_129: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                    match ((&mut (*(*(temporary!(
                        __tmp_129,
                        (&raw mut __tmp_129).write(Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        })))
                    )))
                    .as_deref_mut()
                    .map_or(::std::ptr::null_mut(), |v| v as *mut Temporary))
                    .n as *mut i32),)
                    {
                        (__tmp_128,) => {
                            (get).write((values).try_emplace((keys[(3) as usize]), || (*__tmp_128)))
                        }
                    }
                });
                object!(
                    deref,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |deref| {
                        temporary!(__tmp_131: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                        match ((&mut (*(*temporary!(
                            __tmp_131,
                            (&raw mut __tmp_131).write(Some(Box::new({
                                let mut __v: Temporary = ZeroInitialization::zero_init();
                                Temporary::constructor_1(&raw mut __v);
                                __v
                            })))
                        ))
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const Temporary as *mut Temporary
                        }))
                        .n as *mut i32),)
                        {
                            (__tmp_130,) => (deref)
                                .write((values).try_emplace((keys[(4) as usize]), || (*__tmp_130))),
                        }
                    }
                );
                object!(
                    indirect,
                    ((BidirectionalIterator<(i32, i32)>, bool)),
                    |indirect| {
                        temporary!(__tmp_133: Option<Box<Option<Box<Temporary>>>> = ZeroInitialization::zero_init());
                        match ((&mut (*(*(*temporary!(
                            __tmp_133,
                            (&raw mut __tmp_133).write(Some(Box::new({
                                let mut __v: Option<Box<Temporary>> =
                                    ZeroInitialization::zero_init();
                                (&raw mut __v).write(Some(Box::new({
                                    let mut __v: Temporary = ZeroInitialization::zero_init();
                                    Temporary::constructor_1(&raw mut __v);
                                    __v
                                })));
                                __v
                            })))
                        ))
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const Option<Box<Temporary>> as *mut Option<Box<Temporary>>
                        }))
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const Temporary as *mut Temporary
                        }))
                        .n as *mut i32),)
                        {
                            (__tmp_132,) => (indirect)
                                .write((values).try_emplace((keys[(5) as usize]), || (*__tmp_132))),
                        }
                    }
                );
                assert!(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (6)))
                        && ((index) == (1)))
                );
                assert!(
                    (((((((((arrow).1) as i32) == (!(hit != 0) as i32))
                        && ((((nested).1) as i32) == (!(hit != 0) as i32)))
                        && ((((element).1) as i32) == (!(hit != 0) as i32)))
                        && ((((get).1) as i32) == (!(hit != 0) as i32)))
                        && ((((deref).1) as i32) == (!(hit != 0) as i32)))
                        && ((((indirect).1) as i32) == (!(hit != 0) as i32)))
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
                            ((*(values).subscript(&(k), || 0_i32))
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
                            object!(references, (Map<i32, (i32, Held)>), |references| {
                                (references).write(Map::new())
                            });
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                {
                                    let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                        ZeroInitialization::zero_init();
                                    (&raw mut __v).write((references).try_emplace((key), || {
                                        let mut __v: Held = ZeroInitialization::zero_init();
                                        Held::constructor_2(
                                            &raw mut __v,
                                            LvalueRef::bind(&ordinary),
                                        );
                                        __v
                                    }));
                                };
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            index = 0;
                            let mut value: i32 = 0;
                            {
                                temporary!(__tmp_135: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                temporary!(__tmp_136: Option<Box<Temporary>> = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        match ((if (choose != 0) {
                                            (&mut (*(*temporary!(
                                                __tmp_135,
                                                (&raw mut __tmp_135).write(Some(Box::new({
                                                    let mut __v: Temporary =
                                                        ZeroInitialization::zero_init();
                                                    Temporary::constructor_1(&raw mut __v);
                                                    __v
                                                })))
                                            ))
                                            .as_deref()
                                            .map_or(::std::ptr::null_mut(), |v| {
                                                v as *const Temporary as *mut Temporary
                                            }))
                                            .n
                                                as *mut i32)
                                        } else {
                                            (&mut (*(*temporary!(
                                                __tmp_136,
                                                (&raw mut __tmp_136).write(Some(Box::new({
                                                    let mut __v: Temporary =
                                                        ZeroInitialization::zero_init();
                                                    Temporary::constructor_1(&raw mut __v);
                                                    __v
                                                })))
                                            ))
                                            .as_deref()
                                            .map_or(::std::ptr::null_mut(), |v| {
                                                v as *const Temporary as *mut Temporary
                                            }))
                                            .data
                                                [(index.postfix_inc()) as usize]
                                                as *mut i32)
                                        }
                                            as *mut i32),)
                                        {
                                            (__tmp_134,) => (&raw mut __v).write(
                                                (references).try_emplace((key), || {
                                                    let mut __v: Held =
                                                        ZeroInitialization::zero_init();
                                                    Held::constructor_2(
                                                        &raw mut __v,
                                                        LvalueRef::bind(__tmp_134),
                                                    );
                                                    __v
                                                }),
                                            ),
                                        };
                                    };
                                    value = (*(*(references)
                                        .subscript(&(key), || <Held>::default_constructed()))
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
                            object!(owners, (Map<i32, (i32, Held)>), |owners| (owners)
                                .write(Map::new()));
                            {
                                temporary!(__tmp_138: Owner = ZeroInitialization::zero_init());
                                {
                                    {
                                        let mut __v: (BidirectionalIterator<(i32, Held)>, bool) =
                                            ZeroInitialization::zero_init();
                                        match ((((Owner::value(LvalueRef::bind(
                                            &mut (*(temporary!(
                                                __tmp_138,
                                                Owner::constructor_1(&raw mut __tmp_138)
                                            ))),
                                        )))
                                        .as_ptr()
                                            as *const i32)
                                            as *const i32),)
                                        {
                                            (__tmp_137,) => (&raw mut __v).write(
                                                (owners).try_emplace((key), || {
                                                    let mut __v: Held =
                                                        ZeroInitialization::zero_init();
                                                    Held::constructor_2(
                                                        &raw mut __v,
                                                        LvalueRef::bind(__tmp_137),
                                                    );
                                                    __v
                                                }),
                                            ),
                                        };
                                    };
                                    value = (*(*(owners)
                                        .subscript(&(key), || <Held>::default_constructed()))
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
    object!(
        move_only,
        (Map<i32, (i32, (Option<Box<Noncopy>>, i32))>),
        |move_only| (move_only).write(Map::new())
    );
    object!(
        move_new,
        (
            (
                BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                bool
            )
        ),
        |move_new| {
            temporary!(__tmp_140: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
            temporary!(__tmp_142: i32 = ZeroInitialization::zero_init());
            match (
                (temporary!(
                    __tmp_140,
                    (&raw mut __tmp_140).write(Some(Box::new(<Noncopy>::default())))
                ) as *mut Option<Box<Noncopy>>),
                (temporary!(__tmp_142 = 7) as *mut i32),
            ) {
                (__tmp_139, __tmp_141) => (move_new).write((move_only).try_emplace((key), || {
                    let mut __v: (Option<Box<Noncopy>>, i32) = ZeroInitialization::zero_init();
                    (&raw mut __v).write((
                        ({
                            let mut __v: Option<Box<Noncopy>> = ZeroInitialization::zero_init();
                            (&raw mut __v).write((*__tmp_139).take());
                            __v
                        }),
                        (cpp_move!(__tmp_141)),
                    ));
                    __v
                })),
            }
        }
    );
    object!(
        move_hit,
        (
            (
                BidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
                bool
            )
        ),
        |move_hit| {
            temporary!(__tmp_144: Option<Box<Noncopy>> = ZeroInitialization::zero_init());
            temporary!(__tmp_146: i32 = ZeroInitialization::zero_init());
            match (
                (temporary!(
                    __tmp_144,
                    (&raw mut __tmp_144).write(Some(Box::new(<Noncopy>::default())))
                ) as *mut Option<Box<Noncopy>>),
                (temporary!(__tmp_146 = 9) as *mut i32),
            ) {
                (__tmp_143, __tmp_145) => (move_hit).write((move_only).try_emplace((key), || {
                    let mut __v: (Option<Box<Noncopy>>, i32) = ZeroInitialization::zero_init();
                    (&raw mut __v).write((
                        ({
                            let mut __v: Option<Box<Noncopy>> = ZeroInitialization::zero_init();
                            (&raw mut __v).write((*__tmp_143).take());
                            __v
                        }),
                        (cpp_move!(__tmp_145)),
                    ));
                    __v
                })),
            }
        }
    );
    assert!((((move_new).1) && (!((move_hit).1))));
    {
        temporary!(__tmp_147: *mut (i32, (Option<Box<Noncopy>>, i32)) = ZeroInitialization::zero_init());
        temporary!(__tmp_148: *mut (i32, (Option<Box<Noncopy>>, i32)) = ZeroInitialization::zero_init());
        assert!(
            ((((*(((*(*temporary!(
                __tmp_147,
                (&raw mut __tmp_147).write(
                    Indirection::indirection((&mut (move_new).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1)
                .0)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| v as *const Noncopy
                    as *mut Noncopy))
            .n) == (5))
                && ((((*(*temporary!(
                    __tmp_148,
                    (&raw mut __tmp_148).write(
                        Indirection::indirection((&mut (move_hit).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1)
                    .1)
                    == (7)))
        )
    };
    object!(strings, (Map<i32, (i32, Vec<libc::c_char>)>), |strings| {
        (strings).write(Map::new())
    });
    object!(text, (Vec<libc::c_char>), |text| (text).write(
        std::slice::from_raw_parts(
            (c"value".as_ptr()),
            (0..)
                .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                .count()
                + 1
        )
        .to_vec(),
    ));
    {
        let mut __v: (BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) =
            ZeroInitialization::zero_init();
        (&raw mut __v).write((strings).try_emplace((key), || {
            let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
            (&raw mut __v).write(
                std::slice::from_raw_parts(
                    (c"original".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"original".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec(),
            );
            __v
        }));
    };
    object!(
        string_hit,
        ((BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)),
        |string_hit| match (({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
            &mut text
        } as *mut Vec<libc::c_char>),)
        {
            (__tmp_149,) => {
                (string_hit).write((strings).try_emplace((key), || {
                    let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                    (&raw mut __v).write(std::mem::replace(&mut (*__tmp_149), vec![0]));
                    __v
                }))
            }
        }
    );
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (3))
            && (!((string_hit).1)))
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
    object!(
        string_new,
        ((BidirectionalIterator<(i32, Vec<libc::c_char>)>, bool)),
        |string_new| match (({
            (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)).prefix_inc();
            &mut text
        } as *mut Vec<libc::c_char>),)
        {
            (__tmp_150,) => {
                (string_new).write((strings).try_emplace((key), || {
                    let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
                    (&raw mut __v).write(std::mem::replace(&mut (*__tmp_150), vec![0]));
                    __v
                }))
            }
        }
    );
    {
        temporary!(__tmp_151: *mut (i32, Vec<libc::c_char>) = ZeroInitialization::zero_init());
        assert!(
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (4))
                && ((string_new).1))
                && (((*(*temporary!(
                    __tmp_151,
                    (&raw mut __tmp_151).write(
                        Indirection::indirection((&mut (string_new).0).bind_lvalue_const())
                            .as_ptr()
                    )
                )))
                .1) == {
                    std::slice::from_raw_parts(
                        (c"value".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"value".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
        )
    };
    return 0;
}
impl Constructor<()> for Item {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for Held {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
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

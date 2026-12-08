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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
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
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0))).bind_lvalue(),
        );
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn receiver_2(m: *mut UnsafeMap<i32, (i32, Item)>) -> *mut UnsafeMap<i32, (i32, Item)> {
    PrefixIncrement::prefix_increment(
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1))).bind_lvalue(),
    );
    return m;
}
pub unsafe fn place_3(n: *mut i32) -> *mut i32 {
    PrefixIncrement::prefix_increment(
        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1))).bind_lvalue(),
    );
    return n;
}
pub static mut temporary_calls_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct Temporary {
    pub n: i32,
    pub data: [i32; 2],
}
impl Temporary {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).n).write(5);
        (&raw mut (*this).data).write([6, 7]);
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4)))
                .bind_lvalue(),
        );
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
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
#[derive(CppRecord, Destructible, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Conversions)]
#[conversions(move)]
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
    pub unsafe fn value(this: *mut Self) -> *const i32 {
        return &(*(*this).ptr.as_deref().map_or(::std::ptr::null_mut(), |v| {
            v as *const Temporary as *mut Temporary
        }))
        .n;
    }
}
#[repr(C)]
#[derive(CppRecord, Destructible, Conversions)]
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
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
pub static mut global_values_7: std::cell::LazyCell<UnsafeMap<i32, (i32, i32)>> =
    std::cell::LazyCell::new(|| unsafe { UnsafeMap::new() });
pub static mut global_key_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut conditional_key_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut owned_key_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut global_a_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_b_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_choose_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut global_temporary_14: std::cell::LazyCell<(
    UnsafeBidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __tmp_1: Temporary;
        match ((&mut (*{
            __tmp_1 = make_temporary_5();
            &mut __tmp_1
        })
        .n as *mut i32),)
        {
            (__tmp_0,) => (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7))
                .try_emplace(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_8)),
                    || (*__tmp_0),
                ),
        }
    }
});
pub static mut global_conditional_15: std::cell::LazyCell<(
    UnsafeBidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    match (
        (if (*std::cell::LazyCell::force_mut(&mut *&raw mut global_choose_13)) {
            ((PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11))).bind_lvalue(),
            )
            .as_ptr() as *mut i32) as *mut i32)
        } else {
            ((PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12))).bind_lvalue(),
            )
            .as_ptr() as *mut i32) as *mut i32)
        } as *mut i32),
    ) {
        (__tmp_2,) => (*std::cell::LazyCell::force_mut(&mut *&raw mut global_values_7))
            .try_emplace(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut conditional_key_9)),
                || (*__tmp_2),
            ),
    }
});
pub static mut global_owned_16: std::cell::LazyCell<(
    UnsafeBidirectionalIterator<(i32, i32)>,
    bool,
)> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __tmp_4: Option<Box<Temporary>>;
        match ((&mut (*(*{
            __tmp_4 = Some(Box::new({
                let mut __v: Temporary = ZeroInitialization::zero_init();
                Temporary::constructor_1(&raw mut __v);
                __v
            }));
            &mut __tmp_4
        })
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
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_14)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_temporary_14)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (5))
    );
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_16)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_owned_16)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (5))
    );
    assert!(
        ((((*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_15)).1)
            && (((*Indirection::indirection(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_conditional_15)).0)
                    .bind_lvalue_const()
            )
            .as_ptr())
            .1) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_a_11)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut global_b_12)) == (1))
    );
    let mut m: UnsafeMap<i32, (i32, Item)> = UnsafeMap::new();
    let mut key: i32 = 0;
    let mut counter: i32 = 0;
    m.try_emplace(key, || {
        let mut __v: Item = ZeroInitialization::zero_init();
        Item::constructor_2(&raw mut __v, LvalueRef::bind(&mut counter), 3);
        __v
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) = 0;
    let mut hit: (UnsafeBidirectionalIterator<(i32, Item)>, bool) = match (
        (receiver_2(&mut m) as *mut UnsafeMap<i32, (i32, Item)>),
        ((PrefixIncrement::prefix_increment((place_3(&mut counter)).bind_lvalue()).as_ptr()
            as *mut i32) as *mut i32),
    ) {
        (__tmp_5, __tmp_6) => (*__tmp_5).try_emplace(key, || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_6), 2);
            __v
        }),
    };
    assert!(
        ((((counter) == (4)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (2)))
            && (!(hit.1))
    );
    PrefixIncrement::prefix_increment((&mut key).bind_lvalue());
    let mut inserted: (UnsafeBidirectionalIterator<(i32, Item)>, bool) = match (
        ((PrefixIncrement::prefix_increment((&mut counter).bind_lvalue()).as_ptr() as *mut i32)
            as *mut i32),
    ) {
        (__tmp_7,) => m.try_emplace(key, || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_7), 2);
            __v
        }),
    };
    assert!(
        (((counter) == (7)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (inserted.1)
    );
    let mut assigned: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
        match ((match ({ 9 }, (&mut counter as *mut i32)) {
            (__tmp_10, __tmp_9) => {
                __tmp_9.write(__tmp_10);
                __tmp_9
            }
        } as *mut i32),)
        {
            (__tmp_8,) => m.try_emplace(key, || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_8), 2);
                __v
            }),
        };
    assert!(
        (((counter) == (9)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (1)))
            && (!(assigned.1))
    );
    PrefixIncrement::prefix_increment((&mut key).bind_lvalue());
    let mut compound: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
        match ((match ({ 4 }, (&mut counter as *mut i32)) {
            (__tmp_13, __tmp_12) => {
                __tmp_12.write((*__tmp_12) + __tmp_13);
                __tmp_12
            }
        } as *mut i32),)
        {
            (__tmp_11,) => m.try_emplace(key, || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_11), 2);
                __v
            }),
        };
    assert!(
        (((counter) == (15)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (2)))
            && (compound.1)
    );
    assert!(
        (((*Indirection::indirection((&mut inserted.0).bind_lvalue_const()).as_ptr())
            .1
            .value)
            == (7))
            && (((*Indirection::indirection((&mut compound.0).bind_lvalue_const()).as_ptr())
                .1
                .value)
                == (15))
    );
    let mut array: [i32; 2] = [0, 0];
    let mut index: i32 = 0;
    PrefixIncrement::prefix_increment((&mut key).bind_lvalue());
    match (((PrefixIncrement::prefix_increment(
        (&mut array[({
            let mut __v: i32 = ZeroInitialization::zero_init();
            PostfixIncrement::postfix_increment(&raw mut __v, (&mut index).bind_lvalue());
            __v
        }) as usize])
            .bind_lvalue(),
    )
    .as_ptr() as *mut i32) as *mut i32),)
    {
        (__tmp_14,) => m.try_emplace(key, || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_14), 3);
            __v
        }),
    };
    assert!(
        (((index) == (1)) && ((array[(0) as usize]) == (4)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (3))
    );
    PrefixIncrement::prefix_increment((&mut key).bind_lvalue());
    match ((match (
        { 5 },
        (&mut array[({
            let mut __v: i32 = ZeroInitialization::zero_init();
            PostfixIncrement::postfix_increment(&raw mut __v, (&mut index).bind_lvalue());
            __v
        }) as usize] as *mut i32),
    ) {
        (__tmp_17, __tmp_16) => {
            __tmp_16.write(__tmp_17);
            __tmp_16
        }
    } as *mut i32),)
    {
        (__tmp_15,) => m.try_emplace(key, || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_15), 3);
            __v
        }),
    };
    assert!(
        (((index) == (2)) && ((array[(1) as usize]) == (8)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4))
    );
    match ((match ({ ((counter) + (1)) }, (&mut counter as *mut i32)) {
        (__tmp_20, __tmp_19) => {
            __tmp_19.write(__tmp_20);
            __tmp_19
        }
    } as *mut i32),)
    {
        (__tmp_18,) => m.try_emplace(key, || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_18), 3);
            __v
        }),
    };
    assert!(
        ((counter) == (16)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4))
    );
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut choose: bool = false;
    match ((if choose {
        ((PrefixIncrement::prefix_increment((&mut a).bind_lvalue()).as_ptr() as *mut i32)
            as *mut i32)
    } else {
        ((PrefixIncrement::prefix_increment((&mut b).bind_lvalue()).as_ptr() as *mut i32)
            as *mut i32)
    } as *mut i32),)
    {
        (__tmp_21,) => m.try_emplace(key, || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_21), 3);
            __v
        }),
    };
    assert!(
        (((a) == (0)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4))
    );
    choose = true;
    match ((if choose {
        ((PrefixIncrement::prefix_increment((&mut a).bind_lvalue()).as_ptr() as *mut i32)
            as *mut i32)
    } else {
        ((PrefixIncrement::prefix_increment((&mut b).bind_lvalue()).as_ptr() as *mut i32)
            as *mut i32)
    } as *mut i32),)
    {
        (__tmp_22,) => m.try_emplace(key, || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_22), 3);
            __v
        }),
    };
    assert!(
        (((a) == (1)) && ((b) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4))
    );
    match (({
        PrefixIncrement::prefix_increment((&mut counter).bind_lvalue());
        &mut counter
    } as *mut i32),)
    {
        (__tmp_23,) => m.try_emplace(key, || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_23), 3);
            __v
        }),
    };
    assert!(
        ((counter) == (17)) && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_0)) == (4))
    );
    let mut unsigned_map: UnsafeMap<i32, (i32, u32)> = UnsafeMap::new();
    let mut n: u32 = !0_u32;
    let mut wrapped: (UnsafeBidirectionalIterator<(i32, u32)>, bool) =
        match ((match ({ 1_u32 }, (&mut n as *mut u32)) {
            (__tmp_26, __tmp_25) => {
                __tmp_25.write((*__tmp_25).wrapping_add(__tmp_26));
                __tmp_25
            }
        } as *mut u32),)
        {
            (__tmp_24,) => unsigned_map.try_emplace(key, || (*__tmp_24)),
        };
    assert!(
        ((n) == (0_u32))
            && (((*Indirection::indirection((&mut wrapped.0).bind_lvalue_const()).as_ptr()).1)
                == (0_u32))
    );
    let mut bytes: [u8; 2] = [255_u8, 0_u8];
    index = 0;
    PrefixIncrement::prefix_increment((&mut key).bind_lvalue());
    let mut narrowed: (UnsafeBidirectionalIterator<(i32, u32)>, bool) = match ((match (
        { 2 },
        (&mut bytes[({
            let mut __v: i32 = ZeroInitialization::zero_init();
            PostfixIncrement::postfix_increment(&raw mut __v, (&mut index).bind_lvalue());
            __v
        }) as usize] as *mut u8),
    ) {
        (__tmp_29, __tmp_28) => {
            __tmp_28.write((((*__tmp_28) as i32) + __tmp_29) as u8);
            __tmp_28
        }
    } as *mut u8),)
    {
        (__tmp_27,) => unsigned_map.try_emplace(key, || ((*__tmp_27) as u32)),
    };
    assert!(
        (((index) == (1)) && ((bytes[(0) as usize] as i32) == (1)))
            && (((*Indirection::indirection((&mut narrowed.0).bind_lvalue_const()).as_ptr()).1)
                == (1_u32))
    );
    let mut changed: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
    (*changed.subscript(&key, || 0_i32)) = 10;
    let mut effects: i32 = 0;
    let mut erased: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = match (({
        changed.erase_key(&key);
        (PrefixIncrement::prefix_increment((&mut effects).bind_lvalue()).as_ptr() as *mut i32)
    } as *mut i32),)
    {
        (__tmp_30,) => changed.try_emplace(key, || (*__tmp_30)),
    };
    assert!(
        (((effects) == (1)) && (erased.1))
            && (((*Indirection::indirection((&mut erased.0).bind_lvalue_const()).as_ptr()).1)
                == (1))
    );
    let mut updated: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = match (({
        PrefixIncrement::prefix_increment(
            (&mut (*changed.subscript(&key, || 0_i32))).bind_lvalue(),
        );
        (PrefixIncrement::prefix_increment((&mut effects).bind_lvalue()).as_ptr() as *mut i32)
    } as *mut i32),)
    {
        (__tmp_31,) => changed.try_emplace(key, || (*__tmp_31)),
    };
    assert!(
        (((effects) == (2)) && (!(updated.1)))
            && (((*Indirection::indirection((&mut updated.0).bind_lvalue_const()).as_ptr()).1)
                == (2))
    );
    let mut pointers: UnsafeMap<i32, (i32, *mut i32)> = UnsafeMap::new();
    let mut p: *mut i32 = array.as_mut_ptr();
    let mut pointer: (UnsafeBidirectionalIterator<(i32, *mut i32)>, bool) =
        match ((match ({ 1 }, (&mut p as *mut *mut i32)) {
            (__tmp_34, __tmp_33) => {
                __tmp_33.write((*__tmp_33).offset((__tmp_34 as isize)));
                __tmp_33
            }
        } as *mut *mut i32),)
        {
            (__tmp_32,) => pointers.try_emplace(key, || (*__tmp_32)),
        };
    assert!(
        ((p) == (array.as_mut_ptr().offset((1) as isize)))
            && (((*Indirection::indirection((&mut pointer.0).bind_lvalue_const()).as_ptr()).1)
                == (p))
    );
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    'loop_: for __begin3 in
                        Iterator::new(keys.as_ptr(), keys.as_ptr().offset((6_i64) as isize))
                    {
                        let mut k: i32 = (*(*__begin3));
                        (*values.subscript(&k, || 0_i32)) = 42;
                    }
                }
                let mut moved: i32 = 0;
                let mut forwarded: i32 = 0;
                let mut xvalue: i32 = 0;
                let mut lvalue: i32 = 0;
                let mut assigned: i32 = 0;
                let mut nested: i32 = 0;
                let mut r0: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = match (
                    ((PrefixIncrement::prefix_increment((&mut moved).bind_lvalue()).as_ptr()
                        as *mut i32) as *mut i32),
                ) {
                    (__tmp_35,) => values.try_emplace(keys[(0) as usize], || (*__tmp_35)),
                };
                let mut r1: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = match (
                    ((PrefixIncrement::prefix_increment((&mut forwarded).bind_lvalue()).as_ptr()
                        as *mut i32) as *mut i32),
                ) {
                    (__tmp_36,) => values.try_emplace(keys[(1) as usize], || (*__tmp_36)),
                };
                let mut r2: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = match (
                    ((PrefixIncrement::prefix_increment((&mut xvalue).bind_lvalue()).as_ptr()
                        as *mut i32) as *mut i32),
                ) {
                    (__tmp_37,) => values.try_emplace(keys[(2) as usize], || (*__tmp_37)),
                };
                let mut r3: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = match (
                    ((PrefixIncrement::prefix_increment((&mut lvalue).bind_lvalue()).as_ptr()
                        as *mut i32) as *mut i32),
                ) {
                    (__tmp_38,) => values.try_emplace(keys[(3) as usize], || (*__tmp_38)),
                };
                let mut r4: (UnsafeBidirectionalIterator<(i32, i32)>, bool) =
                    match ((match ({ 5 }, (&mut assigned as *mut i32)) {
                        (__tmp_41, __tmp_40) => {
                            __tmp_40.write(__tmp_41);
                            __tmp_40
                        }
                    } as *mut i32),)
                    {
                        (__tmp_39,) => values.try_emplace(keys[(4) as usize], || (*__tmp_39)),
                    };
                let mut r5: (UnsafeBidirectionalIterator<(i32, i32)>, bool) =
                    match ((match ({ 1 }, (&mut nested as *mut i32)) {
                        (__tmp_44, __tmp_43) => {
                            __tmp_43.write((*__tmp_43) + __tmp_44);
                            __tmp_43
                        }
                    } as *mut i32),)
                    {
                        (__tmp_42,) => values.try_emplace(keys[(5) as usize], || (*__tmp_42)),
                    };
                assert!(
                    ((((((moved) == (1)) && ((forwarded) == (1))) && ((xvalue) == (1)))
                        && ((lvalue) == (1)))
                        && ((assigned) == (5)))
                        && ((nested) == (1))
                );
                assert!(
                    (((((((r0.1) as i32) == (!(hit != 0) as i32))
                        && (((r1.1) as i32) == (!(hit != 0) as i32)))
                        && (((r2.1) as i32) == (!(hit != 0) as i32)))
                        && (((r3.1) as i32) == (!(hit != 0) as i32)))
                        && (((r4.1) as i32) == (!(hit != 0) as i32)))
                        && (((r5.1) as i32) == (!(hit != 0) as i32))
                );
                'loop_: for __begin2 in
                    Iterator::new(keys.as_ptr(), keys.as_ptr().offset((6_i64) as isize))
                {
                    let mut k: i32 = (*(*__begin2));
                    assert!(
                        ((*values.subscript(&k, || 0_i32))
                            == (if (hit != 0) {
                                42
                            } else {
                                if ((k) == (4)) { 5 } else { 1 }
                            }))
                    );
                }
            }
            PrefixIncrement::prefix_increment((&mut hit).bind_lvalue());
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
                            let mut selected: UnsafeMap<i32, (i32, Item)> = UnsafeMap::new();
                            let keys: [i32; 3] = [0, 1, 2];
                            if (hit != 0) {
                                'loop_: for __begin4 in Iterator::new(
                                    keys.as_ptr(),
                                    keys.as_ptr().offset((3_i64) as isize),
                                ) {
                                    let mut k: i32 = (*(*__begin4));
                                    (*selected.subscript(&k, || <Item>::default_constructed()))
                                        .value = 42;
                                }
                            }
                            let mut a: i32 = 0;
                            let mut b: i32 = 0;
                            let mut c: i32 = 0;
                            let mut d: i32 = 0;
                            let mut e: i32 = 0;
                            let mut f: i32 = 0;
                            let mut prefix: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
                                match ((if (choose != 0) {
                                    ((PrefixIncrement::prefix_increment((&mut a).bind_lvalue())
                                        .as_ptr() as *mut i32)
                                        as *mut i32)
                                } else {
                                    ((PrefixIncrement::prefix_increment((&mut b).bind_lvalue())
                                        .as_ptr() as *mut i32)
                                        as *mut i32)
                                } as *mut i32),)
                                {
                                    (__tmp_45,) => selected.try_emplace(keys[(0) as usize], || {
                                        let mut __v: Item = ZeroInitialization::zero_init();
                                        Item::constructor_2(
                                            &raw mut __v,
                                            LvalueRef::bind(__tmp_45),
                                            2,
                                        );
                                        __v
                                    }),
                                };
                            let mut assignment: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
                                match ((if (choose != 0) {
                                    ((match ({ 5 }, (&mut c as *mut i32)) {
                                        (__tmp_48, __tmp_47) => {
                                            __tmp_47.write(__tmp_48);
                                            __tmp_47
                                        }
                                    }) as *mut i32)
                                } else {
                                    ((match ({ 6 }, (&mut d as *mut i32)) {
                                        (__tmp_50, __tmp_49) => {
                                            __tmp_49.write(__tmp_50);
                                            __tmp_49
                                        }
                                    }) as *mut i32)
                                } as *mut i32),)
                                {
                                    (__tmp_46,) => selected.try_emplace(keys[(1) as usize], || {
                                        let mut __v: Item = ZeroInitialization::zero_init();
                                        Item::constructor_2(
                                            &raw mut __v,
                                            LvalueRef::bind(__tmp_46),
                                            2,
                                        );
                                        __v
                                    }),
                                };
                            let mut compound: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
                                match ((if (choose != 0) {
                                    ((match ({ 1 }, (&mut e as *mut i32)) {
                                        (__tmp_53, __tmp_52) => {
                                            __tmp_52.write((*__tmp_52) + __tmp_53);
                                            __tmp_52
                                        }
                                    }) as *mut i32)
                                } else {
                                    ((match ({ 2 }, (&mut f as *mut i32)) {
                                        (__tmp_55, __tmp_54) => {
                                            __tmp_54.write((*__tmp_54) + __tmp_55);
                                            __tmp_54
                                        }
                                    }) as *mut i32)
                                } as *mut i32),)
                                {
                                    (__tmp_51,) => selected.try_emplace(keys[(2) as usize], || {
                                        let mut __v: Item = ZeroInitialization::zero_init();
                                        Item::constructor_2(
                                            &raw mut __v,
                                            LvalueRef::bind(__tmp_51),
                                            2,
                                        );
                                        __v
                                    }),
                                };
                            assert!(
                                ((a) == (if (choose != 0) {
                                    (if (hit != 0) { 1 } else { 3 })
                                } else {
                                    0
                                })) && ((b)
                                    == (if (choose != 0) {
                                        0
                                    } else {
                                        (if (hit != 0) { 1 } else { 3 })
                                    }))
                            );
                            assert!(
                                ((c) == (if (choose != 0) {
                                    (if (hit != 0) { 5 } else { 7 })
                                } else {
                                    0
                                })) && ((d)
                                    == (if (choose != 0) {
                                        0
                                    } else {
                                        (if (hit != 0) { 6 } else { 8 })
                                    }))
                            );
                            assert!(
                                ((e) == (if (choose != 0) {
                                    (if (hit != 0) { 1 } else { 3 })
                                } else {
                                    0
                                })) && ((f)
                                    == (if (choose != 0) {
                                        0
                                    } else {
                                        (if (hit != 0) { 2 } else { 4 })
                                    }))
                            );
                            assert!(
                                ((((prefix.1) as i32) == (!(hit != 0) as i32))
                                    && (((assignment.1) as i32) == (!(hit != 0) as i32)))
                                    && (((compound.1) as i32) == (!(hit != 0) as i32))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut prefix.0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) { 42 } else { 3 }))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut assignment.0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 7 } else { 8 }
                                    }))
                            );
                            assert!(
                                (((*Indirection::indirection(
                                    (&mut compound.0).bind_lvalue_const()
                                )
                                .as_ptr())
                                .1
                                .value)
                                    == (if (hit != 0) {
                                        42
                                    } else {
                                        if (choose != 0) { 3 } else { 4 }
                                    }))
                            );
                        }
                        PrefixIncrement::prefix_increment((&mut choose).bind_lvalue());
                    }
                }
                let mut values: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
                let keys: [i32; 3] = [0, 1, 2];
                if (hit != 0) {
                    'loop_: for __begin3 in
                        Iterator::new(keys.as_ptr(), keys.as_ptr().offset((3_i64) as isize))
                    {
                        let mut k: i32 = (*(*__begin3));
                        (*values.subscript(&k, || 0_i32)) = 42;
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                let mut member: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_57: Temporary;
                    match ((&mut (*{
                        __tmp_57 = make_temporary_5();
                        &mut __tmp_57
                    })
                    .n as *mut i32),)
                    {
                        (__tmp_56,) => values.try_emplace(keys[(0) as usize], || (*__tmp_56)),
                    }
                };
                let mut nested: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_59: Nested;
                    match ((&mut (*&mut (*{
                        __tmp_59 = make_nested_6();
                        &mut __tmp_59
                    })
                    .inner)
                        .n as *mut i32),)
                    {
                        (__tmp_58,) => values.try_emplace(keys[(1) as usize], || (*__tmp_58)),
                    }
                };
                let mut element: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_61: Temporary;
                    match ((&mut (*{
                        __tmp_61 = make_temporary_5();
                        &mut __tmp_61
                    })
                    .data[({
                        let mut __v: i32 = ZeroInitialization::zero_init();
                        PostfixIncrement::postfix_increment(
                            &raw mut __v,
                            (&mut index).bind_lvalue(),
                        );
                        __v
                    }) as usize] as *mut i32),)
                    {
                        (__tmp_60,) => values.try_emplace(keys[(2) as usize], || (*__tmp_60)),
                    }
                };
                assert!(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (3)))
                        && ((index) == (1))
                );
                assert!(
                    ((((member.1) as i32) == (!(hit != 0) as i32))
                        && (((nested.1) as i32) == (!(hit != 0) as i32)))
                        && (((element.1) as i32) == (!(hit != 0) as i32))
                );
                assert!(
                    ((((*Indirection::indirection((&mut member.0).bind_lvalue_const()).as_ptr())
                        .1)
                        == (if (hit != 0) { 42 } else { 5 }))
                        && (((*Indirection::indirection((&mut nested.0).bind_lvalue_const())
                            .as_ptr())
                        .1) == (if (hit != 0) { 42 } else { 5 })))
                        && (((*Indirection::indirection((&mut element.0).bind_lvalue_const())
                            .as_ptr())
                        .1) == (if (hit != 0) { 42 } else { 6 }))
                );
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: UnsafeMap<i32, (i32, Held)> = UnsafeMap::new();
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                references.try_emplace(key, || {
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
                                let mut __tmp_63: Nested;
                                let mut __tmp_64: Temporary;
                                {
                                    match ((if (choose != 0) {
                                        (&mut (*&mut (*{
                                            __tmp_63 = make_nested_6();
                                            &mut __tmp_63
                                        })
                                        .inner)
                                            .n as *mut i32)
                                    } else {
                                        (&mut (*{
                                            __tmp_64 = make_temporary_5();
                                            &mut __tmp_64
                                        })
                                        .data[({
                                            let mut __v: i32 = ZeroInitialization::zero_init();
                                            PostfixIncrement::postfix_increment(
                                                &raw mut __v,
                                                (&mut index).bind_lvalue(),
                                            );
                                            __v
                                        }) as usize]
                                            as *mut i32)
                                    } as *mut i32),)
                                    {
                                        (__tmp_62,) => references.try_emplace(key, || {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_62),
                                            );
                                            __v
                                        }),
                                    };
                                    value = (*(*references
                                        .subscript(&key, || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 }))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let mut arrays: UnsafeMap<i32, (i32, Held)> = UnsafeMap::new();
                            let ordinary_array: [i32; 2] = [9, 10];
                            if (hit != 0) {
                                arrays.try_emplace(key, || {
                                    let mut __v: Held = ZeroInitialization::zero_init();
                                    Held::constructor_3(&raw mut __v, &ordinary_array, 0);
                                    __v
                                });
                            }
                            before =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                            {
                                let mut __tmp_66: Nested;
                                let mut __tmp_67: Temporary;
                                {
                                    match ((if (choose != 0) {
                                        (&mut (*&mut (*{
                                            __tmp_66 = make_nested_6();
                                            &mut __tmp_66
                                        })
                                        .inner)
                                            .data
                                            as *mut [i32; 2])
                                    } else {
                                        (&mut (*{
                                            __tmp_67 = make_temporary_5();
                                            &mut __tmp_67
                                        })
                                        .data
                                            as *mut [i32; 2])
                                    } as *mut [i32; 2]),)
                                    {
                                        (__tmp_65,) => arrays.try_emplace(key, || {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_3(&raw mut __v, __tmp_65, 0);
                                            __v
                                        }),
                                    };
                                    value = (*(*arrays
                                        .subscript(&key, || <Held>::default_constructed()))
                                    .ptr
                                    .offset((1) as isize))
                                }
                            };
                            assert!(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((value) == (if (hit != 0) { 10 } else { 7 }))
                            );
                        }
                        PrefixIncrement::prefix_increment((&mut choose).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((&mut hit).bind_lvalue());
        }
    }
    {
        let mut hit: i32 = 0;
        'loop_: while ((hit) < (2)) {
            'for_body: {
                let mut values: UnsafeMap<i32, (i32, i32)> = UnsafeMap::new();
                let keys: [i32; 6] = [0, 1, 2, 3, 4, 5];
                if (hit != 0) {
                    'loop_: for __begin3 in
                        Iterator::new(keys.as_ptr(), keys.as_ptr().offset((6_i64) as isize))
                    {
                        let mut k: i32 = (*(*__begin3));
                        (*values.subscript(&k, || 0_i32)) = 42;
                    }
                }
                let mut before: i32 =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4));
                let mut index: i32 = 0;
                let mut arrow: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_69: Option<Box<Temporary>>;
                    match ((&mut (*(*{
                        __tmp_69 = Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }));
                        &mut __tmp_69
                    })
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    }))
                    .n as *mut i32),)
                    {
                        (__tmp_68,) => values.try_emplace(keys[(0) as usize], || (*__tmp_68)),
                    }
                };
                let mut nested: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_71: Option<Box<Nested>>;
                    match ((&mut (*&mut (*(*{
                        __tmp_71 = Some(Box::new({
                            let mut __v: Nested = ZeroInitialization::zero_init();
                            Nested::constructor_1(&raw mut __v);
                            __v
                        }));
                        &mut __tmp_71
                    })
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Nested as *mut Nested
                    }))
                    .inner)
                        .n as *mut i32),)
                    {
                        (__tmp_70,) => values.try_emplace(keys[(1) as usize], || (*__tmp_70)),
                    }
                };
                let mut element: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_73: Option<Box<Temporary>>;
                    match ((&mut (*(*{
                        __tmp_73 = Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }));
                        &mut __tmp_73
                    })
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    }))
                    .data[({
                        let mut __v: i32 = ZeroInitialization::zero_init();
                        PostfixIncrement::postfix_increment(
                            &raw mut __v,
                            (&mut index).bind_lvalue(),
                        );
                        __v
                    }) as usize] as *mut i32),)
                    {
                        (__tmp_72,) => values.try_emplace(keys[(2) as usize], || (*__tmp_72)),
                    }
                };
                let mut get: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_75: Option<Box<Temporary>>;
                    match ((&mut (*(*{
                        __tmp_75 = Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }));
                        &mut __tmp_75
                    })
                    .as_deref_mut()
                    .map_or(::std::ptr::null_mut(), |v| v as *mut Temporary))
                    .n as *mut i32),)
                    {
                        (__tmp_74,) => values.try_emplace(keys[(3) as usize], || (*__tmp_74)),
                    }
                };
                let mut deref: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_77: Option<Box<Temporary>>;
                    match ((&mut (*((*{
                        __tmp_77 = Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }));
                        &mut __tmp_77
                    })
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    })))
                    .n as *mut i32),)
                    {
                        (__tmp_76,) => values.try_emplace(keys[(4) as usize], || (*__tmp_76)),
                    }
                };
                let mut indirect: (UnsafeBidirectionalIterator<(i32, i32)>, bool) = {
                    let mut __tmp_79: Option<Box<Option<Box<Temporary>>>>;
                    match ((&mut (*((*(*{
                        __tmp_79 = Some(Box::new(Some(Box::new({
                            let mut __v: Temporary = ZeroInitialization::zero_init();
                            Temporary::constructor_1(&raw mut __v);
                            __v
                        }))));
                        &mut __tmp_79
                    })
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Option<Box<Temporary>> as *mut Option<Box<Temporary>>
                    }))
                    .as_deref()
                    .map_or(::std::ptr::null_mut(), |v| {
                        v as *const Temporary as *mut Temporary
                    })))
                    .n as *mut i32),)
                    {
                        (__tmp_78,) => values.try_emplace(keys[(5) as usize], || (*__tmp_78)),
                    }
                };
                assert!(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut temporary_calls_4))
                        == ((before) + (6)))
                        && ((index) == (1))
                );
                assert!(
                    (((((((arrow.1) as i32) == (!(hit != 0) as i32))
                        && (((nested.1) as i32) == (!(hit != 0) as i32)))
                        && (((element.1) as i32) == (!(hit != 0) as i32)))
                        && (((get.1) as i32) == (!(hit != 0) as i32)))
                        && (((deref.1) as i32) == (!(hit != 0) as i32)))
                        && (((indirect.1) as i32) == (!(hit != 0) as i32))
                );
                'loop_: for __begin2 in
                    Iterator::new(keys.as_ptr(), keys.as_ptr().offset((6_i64) as isize))
                {
                    let mut k: i32 = (*(*__begin2));
                    assert!(
                        ((*values.subscript(&k, || 0_i32))
                            == (if (hit != 0) {
                                42
                            } else {
                                if ((k) == (2)) { 6 } else { 5 }
                            }))
                    );
                }
                {
                    let mut choose: i32 = 0;
                    'loop_: while ((choose) < (2)) {
                        'for_body: {
                            let mut references: UnsafeMap<i32, (i32, Held)> = UnsafeMap::new();
                            let mut ordinary: i32 = 9;
                            if (hit != 0) {
                                references.try_emplace(key, || {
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
                                let mut __tmp_81: Option<Box<Temporary>>;
                                let mut __tmp_82: Option<Box<Temporary>>;
                                {
                                    match ((if (choose != 0) {
                                        (&mut (*(*{
                                            __tmp_81 = Some(Box::new({
                                                let mut __v: Temporary =
                                                    ZeroInitialization::zero_init();
                                                Temporary::constructor_1(&raw mut __v);
                                                __v
                                            }));
                                            &mut __tmp_81
                                        })
                                        .as_deref()
                                        .map_or(::std::ptr::null_mut(), |v| {
                                            v as *const Temporary as *mut Temporary
                                        }))
                                        .n as *mut i32)
                                    } else {
                                        (&mut (*(*{
                                            __tmp_82 = Some(Box::new({
                                                let mut __v: Temporary =
                                                    ZeroInitialization::zero_init();
                                                Temporary::constructor_1(&raw mut __v);
                                                __v
                                            }));
                                            &mut __tmp_82
                                        })
                                        .as_deref()
                                        .map_or(::std::ptr::null_mut(), |v| {
                                            v as *const Temporary as *mut Temporary
                                        }))
                                        .data[({
                                            let mut __v: i32 = ZeroInitialization::zero_init();
                                            PostfixIncrement::postfix_increment(
                                                &raw mut __v,
                                                (&mut index).bind_lvalue(),
                                            );
                                            __v
                                        }) as usize]
                                            as *mut i32)
                                    } as *mut i32),)
                                    {
                                        (__tmp_80,) => references.try_emplace(key, || {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_80),
                                            );
                                            __v
                                        }),
                                    };
                                    value = (*(*references
                                        .subscript(&key, || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut temporary_calls_4
                                )) == ((before) + (1)))
                                    && ((index) == (if (choose != 0) { 0 } else { 1 }))
                            );
                            assert!(
                                ((value)
                                    == (if (hit != 0) {
                                        9
                                    } else {
                                        if (choose != 0) { 5 } else { 6 }
                                    }))
                            );
                            let mut owners: UnsafeMap<i32, (i32, Held)> = UnsafeMap::new();
                            {
                                let mut __tmp_84: Owner = ZeroInitialization::zero_init();
                                {
                                    match ((Owner::value(
                                        &mut (*({
                                            Owner::constructor_1(&raw mut __tmp_84);
                                            &mut __tmp_84
                                        })),
                                    ) as *const i32),)
                                    {
                                        (__tmp_83,) => owners.try_emplace(key, || {
                                            let mut __v: Held = ZeroInitialization::zero_init();
                                            Held::constructor_2(
                                                &raw mut __v,
                                                LvalueRef::bind(__tmp_83),
                                            );
                                            __v
                                        }),
                                    };
                                    value = (*(*owners
                                        .subscript(&key, || <Held>::default_constructed()))
                                    .ptr)
                                }
                            };
                            assert!(((value) == (5)));
                        }
                        PrefixIncrement::prefix_increment((&mut choose).bind_lvalue());
                    }
                }
            }
            PrefixIncrement::prefix_increment((&mut hit).bind_lvalue());
        }
    }
    let mut move_only: UnsafeMap<i32, (i32, (Option<Box<Noncopy>>, i32))> = UnsafeMap::new();
    let mut move_new: (
        UnsafeBidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
        bool,
    ) = {
        let mut __tmp_86: Option<Box<Noncopy>>;
        match (({
            __tmp_86 = Some(Box::new(<Noncopy>::default()));
            &mut __tmp_86
        } as *mut Option<Box<Noncopy>>),)
        {
            (__tmp_85,) => move_only.try_emplace(key, || ((*__tmp_85).take(), 7)),
        }
    };
    let mut move_hit: (
        UnsafeBidirectionalIterator<(i32, (Option<Box<Noncopy>>, i32))>,
        bool,
    ) = {
        let mut __tmp_88: Option<Box<Noncopy>>;
        match (({
            __tmp_88 = Some(Box::new(<Noncopy>::default()));
            &mut __tmp_88
        } as *mut Option<Box<Noncopy>>),)
        {
            (__tmp_87,) => move_only.try_emplace(key, || ((*__tmp_87).take(), 9)),
        }
    };
    assert!((move_new.1) && (!(move_hit.1)));
    assert!(
        (((*(*Indirection::indirection((&mut move_new.0).bind_lvalue_const()).as_ptr())
            .1
            .0
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| v as *const Noncopy
                as *mut Noncopy))
        .n) == (5))
            && (((*Indirection::indirection((&mut move_hit.0).bind_lvalue_const()).as_ptr())
                .1
                .1)
                == (7))
    );
    let mut strings: UnsafeMap<i32, (i32, Vec<libc::c_char>)> = UnsafeMap::new();
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"value".as_ptr(),
        (0..)
            .take_while(|&i| *c"value".as_ptr().add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    strings.try_emplace(key, || {
        std::slice::from_raw_parts(
            c"original".as_ptr(),
            (0..)
                .take_while(|&i| *c"original".as_ptr().add(i) != 0)
                .count()
                + 1,
        )
        .to_vec()
    });
    let mut string_hit: (UnsafeBidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = match (({
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1))).bind_lvalue(),
        );
        &mut text
    }
        as *mut Vec<libc::c_char>),)
    {
        (__tmp_89,) => strings.try_emplace(key, || {
            let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
            (&raw mut __v).write(std::mem::replace(&mut (*__tmp_89), vec![0]));
            __v
        }),
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (3)) && (!(string_hit.1)))
            && (text == {
                std::slice::from_raw_parts(
                    c"value".as_ptr(),
                    (0..)
                        .take_while(|&i| *c"value".as_ptr().add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
    );
    PrefixIncrement::prefix_increment((&mut key).bind_lvalue());
    let mut string_new: (UnsafeBidirectionalIterator<(i32, Vec<libc::c_char>)>, bool) = match (({
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1))).bind_lvalue(),
        );
        &mut text
    }
        as *mut Vec<libc::c_char>),)
    {
        (__tmp_90,) => strings.try_emplace(key, || {
            let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
            (&raw mut __v).write(std::mem::replace(&mut (*__tmp_90), vec![0]));
            __v
        }),
    };
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut visits_1)) == (4)) && (string_new.1))
            && ((*Indirection::indirection((&mut string_new.0).bind_lvalue_const()).as_ptr()).1
                == {
                    std::slice::from_raw_parts(
                        c"value".as_ptr(),
                        (0..)
                            .take_while(|&i| *c"value".as_ptr().add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                })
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

#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut calls_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut made_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
#[constructor(constructor_3, LvalueRef<Const<Item >>)]
#[constructor(constructor_4, RvalueRef<Item >)]
pub struct Item {
    pub value: i32,
}
impl Item {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<Item>>) {
        let other = (other.as_ptr() as *const Item);
        (&raw mut (*this).value).write((*other).value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)).prefix_inc();
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<Item>) {
        let other = (other.as_ptr() as *mut Item);
        (&raw mut (*this).value).write((*other).value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)).prefix_inc();
        (*other).value = -1_i32;
    }
}
impl Default for Item {
    fn default() -> Self {
        unsafe { Item { value: 0 } }
    }
}
pub unsafe fn argument_4(item: LvalueRef<Item>) -> LvalueRef<Item> {
    let item = (item.as_ptr() as *mut Item);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return LvalueRef::bind(item);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable, Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<i32 >, i32 )]
pub struct RefItem {
    pub value: i32,
}
impl RefItem {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, counter: LvalueRef<i32>, mut amount: i32) {
        let counter = (counter.as_ptr() as *mut i32);
        (&raw mut (*this).value).write({
            (*counter) += amount;
            (*counter)
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)).prefix_inc();
    }
}
impl Default for RefItem {
    fn default() -> Self {
        unsafe { RefItem { value: 0 } }
    }
}
pub unsafe fn reference_5(counter: LvalueRef<i32>) -> LvalueRef<i32> {
    let counter = (counter.as_ptr() as *mut i32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return LvalueRef::bind(counter);
}
pub static mut global_map_6: std::cell::LazyCell<Map<i32, (i32, i32)>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Map<i32, (i32, i32)> = {
                let mut __v: Map<i32, (i32, i32)> = ZeroInitialization::zero_init();
                (&raw mut __v).write(Map::new());
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut global_map_6),
                ))
            });
            __static
        }
    });
pub static mut global_key_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut global_counter_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut seed_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_map_6)).subscript(
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_7)),
            || 0_i32,
        )) = 10;
        0
    }
});
pub static mut global_hit_10: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: (BidirectionalIterator<(i32, i32)>, bool) =
                ZeroInitialization::zero_init();
            match (({
                let __tmp_1 =
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_8));
                (*__tmp_1).prefix_inc();
                __tmp_1
            } as *mut i32),)
            {
                (__tmp_0,) => (&raw mut __v).write(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_map_6)).try_emplace(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_7)),
                        || (*__tmp_0),
                    ),
                ),
            };
            __v
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool = {
        temporary!(__tmp_2: *mut (i32, i32) = ZeroInitialization::zero_init());
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_8)) == (1))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut global_hit_10)).1)))
            && (((*(*temporary!(
                __tmp_2,
                (&raw mut __tmp_2).write(
                    Indirection::indirection(
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_hit_10)).0)
                            .bind_lvalue_const()
                    )
                    .as_ptr()
                )
            )))
            .1) == (10))
    };
    let mut rows: i32 = 0;
    {
        let mut subset: i32 = 0;
        'loop_: while ((subset) < (8)) {
            'for_body: {
                {
                    let mut key: i32 = 0;
                    'loop_: while ((key) < (3)) {
                        'for_body: {
                            {
                                let mut initial: i32 = 0;
                                'loop_: while ((initial) < (3)) {
                                    'for_body: {
                                        {
                                            let mut post: i32 = 0;
                                            'loop_: while ((post) < (2)) {
                                                'for_body: {
                                                    object!(m, (Map<i32, (i32, i32)>), |m| (m)
                                                        .write(Map::new()));
                                                    let mut size: i32 = 0;
                                                    {
                                                        let mut k: i32 = 0;
                                                        'loop_: while ((k) < (3)) {
                                                            'for_body: {
                                                                if (((subset) & ((1) << (k))) != 0)
                                                                {
                                                                    (*(m)
                                                                        .subscript(&(k), || {
                                                                            0_i32
                                                                        })) = ((10) + (k));
                                                                    size.prefix_inc();
                                                                }
                                                            }
                                                            k.prefix_inc();
                                                        }
                                                    }
                                                    let mut counter: i32 = initial;
                                                    object!(
                                                        result,
                                                        ((BidirectionalIterator<(i32, i32)>, bool)),
                                                        |result| {
                                                            temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
                                                            if (post != 0) {
                                                                match ((temporary!(
                                                                    __tmp_4 = counter.postfix_inc()
                                                                )
                                                                    as *mut i32),)
                                                                {
                                                                    (__tmp_3,) => (result).write(
                                                                        (m).try_emplace(
                                                                            (key),
                                                                            || (*__tmp_3),
                                                                        ),
                                                                    ),
                                                                };
                                                            } else {
                                                                match (({
                                                                    let __tmp_6 = &mut counter;
                                                                    (*__tmp_6).prefix_inc();
                                                                    __tmp_6
                                                                }
                                                                    as *mut i32),)
                                                                {
                                                                    (__tmp_5,) => (result).write(
                                                                        (m).try_emplace(
                                                                            (key),
                                                                            || (*__tmp_5),
                                                                        ),
                                                                    ),
                                                                };
                                                            }
                                                        }
                                                    );
                                                    let mut hit: bool =
                                                        (((subset) & ((1) << (key))) != (0));
                                                    ok = ((ok as i32)
                                                        & (((counter) == ((initial) + (1)))
                                                            as i32))
                                                        != 0;
                                                    ok = ((ok as i32)
                                                        & (((((result).1) as i32)
                                                            == (!(hit) as i32))
                                                            as i32))
                                                        != 0;
                                                    let mut found: bool = {
                                                        temporary!(__tmp_7: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
                                                        Cpp17EqualityComparable::is_equal(
                                                            (&mut (result).0).bind_lvalue_const(),
                                                            (temporary!(
                                                                __tmp_7,
                                                                (&raw mut __tmp_7)
                                                                    .write((m).find(&(key)))
                                                            ))
                                                            .bind_lvalue_const(),
                                                        )
                                                    };
                                                    ok = ((ok as i32) & (found as i32)) != 0;
                                                    {
                                                        temporary!(__tmp_8: *mut (i32, i32) = ZeroInitialization::zero_init());
                                                        ok = ((ok as i32)
                                                            & ((((*(*temporary!(
                                                                __tmp_8,
                                                                (&raw mut __tmp_8).write(
                                                                    Indirection::indirection(
                                                                        (&mut (result).0)
                                                                            .bind_lvalue_const()
                                                                    )
                                                                    .as_ptr()
                                                                )
                                                            )))
                                                            .0) == (key))
                                                                as i32))
                                                            != 0
                                                    };
                                                    {
                                                        temporary!(__tmp_9: *mut (i32, i32) = ZeroInitialization::zero_init());
                                                        ok = ((ok as i32)
                                                            & ((((*(*temporary!(
                                                                __tmp_9,
                                                                (&raw mut __tmp_9).write(
                                                                    Indirection::indirection(
                                                                        (&mut (result).0)
                                                                            .bind_lvalue_const()
                                                                    )
                                                                    .as_ptr()
                                                                )
                                                            )))
                                                            .1) == (if hit {
                                                                ((10) + (key))
                                                            } else {
                                                                ((initial) + (!(post != 0) as i32))
                                                            }))
                                                                as i32))
                                                            != 0
                                                    };
                                                    {
                                                        temporary!(__tmp_10: usize = ZeroInitialization::zero_init());
                                                        ok = ((ok as i32)
                                                            & (((*temporary!(
                                                                __tmp_10,
                                                                (&raw mut __tmp_10)
                                                                    .write((m).len())
                                                            )) == (((size) + (!(hit) as i32))
                                                                as usize))
                                                                as i32))
                                                            != 0
                                                    };
                                                    rows.prefix_inc();
                                                }
                                                post.prefix_inc();
                                            }
                                        }
                                    }
                                    initial.prefix_inc();
                                }
                            }
                        }
                        key.prefix_inc();
                    }
                }
            }
            subset.prefix_inc();
        }
    }
    object!(items, (Map<i32, (i32, Item)>), |items| (items)
        .write(Map::new()));
    let mut key: i32 = 0;
    {
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            match ((temporary!(__tmp_12 = 10) as *mut i32),) {
                (__tmp_11,) => (&raw mut __v).write((items).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_2(&raw mut __v, (*__tmp_11));
                    __v
                })),
            };
        }
    };
    object!(source, Item::constructor_2(20));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2))
    };
    object!(
        hit,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |hit| match (
            (((argument_4(LvalueRef::bind(&mut source),)).as_ptr() as *mut Item) as *mut Item),
        ) {
            (__tmp_13,) => {
                (hit).write((items).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_3(&raw mut __v, LvalueRef::bind(__tmp_13));
                    __v
                }))
            }
        }
    );
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            as i32))
        != 0;
    {
        temporary!(__tmp_14: *mut (i32, Item) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((!((hit).1))
                && (((*(*temporary!(
                    __tmp_14,
                    (&raw mut __tmp_14).write(
                        Indirection::indirection((&mut (hit).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1
                .value)
                    == (10))) as i32))
            != 0
    };
    object!(
        move_hit,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |move_hit| match (
            (((argument_4(LvalueRef::bind(&mut source),)).as_ptr() as *mut Item) as *mut Item),
        ) {
            (__tmp_15,) => {
                (move_hit).write((items).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_4(&raw mut __v, RvalueRef::bind(__tmp_15));
                    __v
                }))
            }
        }
    );
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            as i32))
        != 0;
    ok = ((ok as i32) & (((!((move_hit).1)) && ((source.value) == (20))) as i32)) != 0;
    key.prefix_inc();
    object!(
        copied,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |copied| match (
            (((argument_4(LvalueRef::bind(&mut source),)).as_ptr() as *mut Item) as *mut Item),
        ) {
            (__tmp_16,) => {
                (copied).write((items).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_3(&raw mut __v, LvalueRef::bind(__tmp_16));
                    __v
                }))
            }
        }
    );
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            as i32))
        != 0;
    {
        temporary!(__tmp_17: *mut (i32, Item) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((copied).1)
                && (((*(*temporary!(
                    __tmp_17,
                    (&raw mut __tmp_17).write(
                        Indirection::indirection((&mut (copied).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1
                .value)
                    == (20))) as i32))
            != 0
    };
    key.prefix_inc();
    object!(
        moved,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |moved| match (
            (((argument_4(LvalueRef::bind(&mut source),)).as_ptr() as *mut Item) as *mut Item),
        ) {
            (__tmp_18,) => {
                (moved).write((items).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_4(&raw mut __v, RvalueRef::bind(__tmp_18));
                    __v
                }))
            }
        }
    );
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (1)))
            as i32))
        != 0;
    {
        temporary!(__tmp_19: *mut (i32, Item) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((((moved).1)
                && (((*(*temporary!(
                    __tmp_19,
                    (&raw mut __tmp_19).write(
                        Indirection::indirection((&mut (moved).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1
                .value)
                    == (20)))
                && ((source.value) == (-1_i32))) as i32))
            != 0
    };
    object!(refs, (Map<i32, (i32, RefItem)>), |refs| (refs)
        .write(Map::new()));
    key = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, RefItem)>, bool) =
                ZeroInitialization::zero_init();
            match ((temporary!(__tmp_21 = 5) as *mut i32),) {
                (__tmp_20,) => (&raw mut __v).write((refs).try_emplace((key), || {
                    let mut __v: RefItem = ZeroInitialization::zero_init();
                    RefItem::constructor_2(
                        &raw mut __v,
                        LvalueRef::bind(&mut counter),
                        (*__tmp_20),
                    );
                    __v
                })),
            };
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = 0;
    object!(
        ref_hit,
        ((BidirectionalIterator<(i32, RefItem)>, bool)),
        |ref_hit| {
            temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
            match (
                (((reference_5(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32) as *mut i32),
                (temporary!(__tmp_24 = 2) as *mut i32),
            ) {
                (__tmp_22, __tmp_23) => (ref_hit).write((refs).try_emplace((key), || {
                    let mut __v: RefItem = ZeroInitialization::zero_init();
                    RefItem::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_22), (*__tmp_23));
                    __v
                })),
            }
        }
    );
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (5))
            && ((counter) == (5)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && (!((ref_hit).1))) as i32))
        != 0;
    key.prefix_inc();
    object!(
        ref_new,
        ((BidirectionalIterator<(i32, RefItem)>, bool)),
        |ref_new| {
            temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
            match (
                (((reference_5(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32) as *mut i32),
                (temporary!(__tmp_27 = 2) as *mut i32),
            ) {
                (__tmp_25, __tmp_26) => (ref_new).write((refs).try_emplace((key), || {
                    let mut __v: RefItem = ZeroInitialization::zero_init();
                    RefItem::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_25), (*__tmp_26));
                    __v
                })),
            }
        }
    );
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (6))
            && ((counter) == (7)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (1)))
            && ((ref_new).1)) as i32))
        != 0;
    {
        temporary!(__tmp_28: *mut (i32, RefItem) = ZeroInitialization::zero_init());
        temporary!(__tmp_29: *mut (i32, RefItem) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((((*(*temporary!(
                __tmp_28,
                (&raw mut __tmp_28).write(
                    Indirection::indirection((&mut (ref_hit).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1
            .value)
                == (5))
                && (((*(*temporary!(
                    __tmp_29,
                    (&raw mut __tmp_29).write(
                        Indirection::indirection((&mut (ref_new).0).bind_lvalue_const()).as_ptr()
                    )
                )))
                .1
                .value)
                    == (7))) as i32))
            != 0
    };
    key = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2))
    };
    object!(
        temporary_hit,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |temporary_hit| {
            temporary!(__tmp_31: Item = ZeroInitialization::zero_init());
            match ((temporary!(__tmp_31, Item::constructor_2(&raw mut __tmp_31, 30)) as *mut Item),)
            {
                (__tmp_30,) => (temporary_hit).write((items).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_4(&raw mut __v, RvalueRef::bind(__tmp_30));
                    __v
                })),
            }
        }
    );
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            && (!((temporary_hit).1))) as i32))
        != 0;
    key.prefix_inc();
    key.prefix_inc();
    key.prefix_inc();
    object!(
        temporary_new,
        ((BidirectionalIterator<(i32, Item)>, bool)),
        |temporary_new| {
            temporary!(__tmp_33: Item = ZeroInitialization::zero_init());
            match ((temporary!(__tmp_33, Item::constructor_2(&raw mut __tmp_33, 40)) as *mut Item),)
            {
                (__tmp_32,) => (temporary_new).write((items).try_emplace((key), || {
                    let mut __v: Item = ZeroInitialization::zero_init();
                    Item::constructor_4(&raw mut __v, RvalueRef::bind(__tmp_32));
                    __v
                })),
            }
        }
    );
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (1)))
            && ((temporary_new).1)) as i32))
        != 0;
    {
        temporary!(__tmp_34: *mut (i32, Item) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*(*temporary!(
                __tmp_34,
                (&raw mut __tmp_34).write(
                    Indirection::indirection((&mut (temporary_new).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1
            .value)
                == (40)) as i32))
            != 0
    };
    libc::printf(
        c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        (rows),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)),
    );
    return if ok { 0 } else { 1 };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const calls_0);
    std::cell::LazyCell::force(&*&raw const made_1);
    std::cell::LazyCell::force(&*&raw const copies_2);
    std::cell::LazyCell::force(&*&raw const moves_3);
    std::cell::LazyCell::force(&*&raw const global_map_6);
    std::cell::LazyCell::force(&*&raw const global_key_7);
    std::cell::LazyCell::force(&*&raw const global_counter_8);
    std::cell::LazyCell::force(&*&raw const seed_9);
    std::cell::LazyCell::force(&*&raw const global_hit_10);
}

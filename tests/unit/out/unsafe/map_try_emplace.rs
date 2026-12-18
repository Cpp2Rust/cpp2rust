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
            let __static: Map<i32, (i32, i32)> = Map::new();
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
        (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_map_6))
            .subscript(
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_7)),
                || 0_i32,
            )
            .bind_lvalue())
        .as_ptr() as *mut i32)) = 10;
        0
    }
});
pub static mut global_hit_10: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        match (({
            let __tmp_1 = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_8));
            (*__tmp_1).prefix_inc();
            __tmp_1
        } as *mut i32),)
        {
            (__tmp_0,) => (*std::cell::LazyCell::force_mut(&mut *&raw mut global_map_6))
                .try_emplace(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_7)),
                    || (*__tmp_0),
                ),
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut ok: bool =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_8)) == (1))
            && (!(*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                &mut *&raw mut global_hit_10,
            ))
                as *const (BidirectionalIterator<(i32, i32)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))))
            && ((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut global_hit_10,
                ))
                    as *const (BidirectionalIterator<(i32, i32)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, i32)>)))
                    .bind_lvalue_const(),
            )
            .as_ptr() as *const (i32, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (10));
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
                                                    let mut m: Map<i32, (i32, i32)> = Map::new();
                                                    let _dtor_m = std::mem::DropGuard::new(
                                                        &raw mut m,
                                                        |__p| unsafe {
                                                            Destructible::destroy(
                                                                ReferenceBinding::bind_lvalue(__p),
                                                            )
                                                        },
                                                    );
                                                    let mut size: i32 = 0;
                                                    {
                                                        let mut k: i32 = 0;
                                                        'loop_: while ((k) < (3)) {
                                                            'for_body: {
                                                                if (((subset) & ((1) << (k))) != 0)
                                                                {
                                                                    (*(((m)
                                                                        .subscript(&(k), || 0_i32)
                                                                        .bind_lvalue())
                                                                    .as_ptr()
                                                                        as *mut i32)) =
                                                                        ((10) + (k));
                                                                    size.prefix_inc();
                                                                }
                                                            }
                                                            k.prefix_inc();
                                                        }
                                                    }
                                                    let mut counter: i32 = initial;
                                                    let mut result: (
                                                        BidirectionalIterator<(i32, i32)>,
                                                        bool,
                                                    ) = {
                                                        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
                                                        if (post != 0) {
                                                            match ((temporary!(
                                                                __tmp_3 = counter.postfix_inc()
                                                            )
                                                                as *mut i32),)
                                                            {
                                                                (__tmp_2,) => (m)
                                                                    .try_emplace((key), || {
                                                                        (*__tmp_2)
                                                                    }),
                                                            }
                                                        } else {
                                                            match (({
                                                                let __tmp_5 = &mut counter;
                                                                (*__tmp_5).prefix_inc();
                                                                __tmp_5
                                                            }
                                                                as *mut i32),)
                                                            {
                                                                (__tmp_4,) => (m)
                                                                    .try_emplace((key), || {
                                                                        (*__tmp_4)
                                                                    }),
                                                            }
                                                        }
                                                    };
                                                    let mut hit: bool =
                                                        (((subset) & ((1) << (key))) != (0));
                                                    ok = ((ok as i32)
                                                        & (((counter) == ((initial) + (1)))
                                                            as i32))
                                                        != 0;
                                                    ok = ((ok as i32)
                                                        & ((((*(((&raw const (*(&mut result
                                                            as *const (
                                                                BidirectionalIterator<(i32, i32)>,
                                                                bool,
                                                            )))
                                                            .1)
                                                            .bind_lvalue_const())
                                                        .as_ptr()
                                                            as *mut bool))
                                                            as i32)
                                                            == (!(hit) as i32))
                                                            as i32))
                                                        != 0;
                                                    let mut found: bool = {
                                                        temporary!(__tmp_6: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
                                                        Cpp17EqualityComparable::is_equal(
                                                            (&mut (*(((&raw const (*(&mut result
                                                                as *const (
                                                                    BidirectionalIterator<(
                                                                        i32,
                                                                        i32,
                                                                    )>,
                                                                    bool,
                                                                )))
                                                                .0)
                                                                .bind_lvalue_const())
                                                            .as_ptr()
                                                                as *mut BidirectionalIterator<(
                                                                    i32,
                                                                    i32,
                                                                )>)))
                                                                .bind_lvalue_const(),
                                                            (temporary!(
                                                                __tmp_6,
                                                                (&raw mut __tmp_6)
                                                                    .write((m).find(&(key)))
                                                            ))
                                                            .bind_lvalue_const(),
                                                        )
                                                    };
                                                    ok = ((ok as i32) & (found as i32)) != 0;
                                                    ok = ( ( ok as i32 ) & ( ( ( ( ( * (((&raw const (*((Indirection::indirection((& mut ( * (((&raw const (*((& mut result  as *const (BidirectionalIterator<(i32, i32)>, bool)))).0).bind_lvalue_const()).as_ptr() as *mut BidirectionalIterator<(i32, i32)> ) ) ).bind_lvalue_const()).as_ptr()  as *const (i32, i32)))).0).bind_lvalue_const()).as_ptr() as *const i32 ) ) ) == ( key ) ) ) as i32 ) ) != 0 ;
                                                    ok = ( ( ok as i32 ) & ( ( ( ( ( * (((&raw const (*((Indirection::indirection((& mut ( * (((&raw const (*((& mut result  as *const (BidirectionalIterator<(i32, i32)>, bool)))).0).bind_lvalue_const()).as_ptr() as *mut BidirectionalIterator<(i32, i32)> ) ) ).bind_lvalue_const()).as_ptr()  as *const (i32, i32)))).1).bind_lvalue_const()).as_ptr() as *mut i32 ) ) ) == ( ( if hit { ( ( 10 ) + ( key ) ) } else { ( ( initial ) + ( ( ! ( ( post != 0 ) ) as i32 ) ) ) } ) ) ) ) as i32 ) ) != 0 ;
                                                    ok = ((ok as i32)
                                                        & ((((m).len())
                                                            == (((size) + (!(hit) as i32))
                                                                as usize))
                                                            as i32))
                                                        != 0;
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
    let mut items: Map<i32, (i32, Item)> = Map::new();
    let _dtor_items = std::mem::DropGuard::new(&raw mut items, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut key: i32 = 0;
    {
        temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_8 = 10) as *mut i32),) {
            (__tmp_7,) => (items).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_2(&raw mut __v, (*__tmp_7));
                __v
            }),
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
    let mut hit: (BidirectionalIterator<(i32, Item)>, bool) = match ((((argument_4(
        LvalueRef::bind(&mut source),
    ))
    .as_ptr() as *mut Item)
        as *mut Item),)
    {
        (__tmp_9,) => (items).try_emplace((key), || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_3(&raw mut __v, LvalueRef::bind(__tmp_9));
            __v
        }),
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            as i32))
        != 0;
    ok = ((ok as i32)
        & (((!(*(((&raw const (*(&mut hit as *const (BidirectionalIterator<(i32, Item)>, bool))).1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)))
            && (((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut hit
                    as *const (BidirectionalIterator<(i32, Item)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, Item)>)))
                    .bind_lvalue_const(),
            )
            .as_ptr() as *const (i32, Item)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Item))
                .value)
                == (10))) as i32))
        != 0;
    let mut move_hit: (BidirectionalIterator<(i32, Item)>, bool) = match ((((argument_4(
        LvalueRef::bind(&mut source),
    ))
    .as_ptr()
        as *mut Item)
        as *mut Item),)
    {
        (__tmp_10,) => (items).try_emplace((key), || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_4(&raw mut __v, RvalueRef::bind(__tmp_10));
            __v
        }),
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            as i32))
        != 0;
    ok = ((ok as i32)
        & (((!(*(((&raw const (*(&mut move_hit
            as *const (BidirectionalIterator<(i32, Item)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool)))
            && ((source.value) == (20))) as i32))
        != 0;
    key.prefix_inc();
    let mut copied: (BidirectionalIterator<(i32, Item)>, bool) = match ((((argument_4(
        LvalueRef::bind(&mut source),
    ))
    .as_ptr()
        as *mut Item)
        as *mut Item),)
    {
        (__tmp_11,) => (items).try_emplace((key), || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_3(&raw mut __v, LvalueRef::bind(__tmp_11));
            __v
        }),
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (3))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            as i32))
        != 0;
    ok = ((ok as i32)
        & (((*(((&raw const (*(&mut copied as *const (BidirectionalIterator<(i32, Item)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && (((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut copied
                    as *const (BidirectionalIterator<(i32, Item)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, Item)>)))
                    .bind_lvalue_const(),
            )
            .as_ptr() as *const (i32, Item)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Item))
                .value)
                == (20))) as i32))
        != 0;
    key.prefix_inc();
    let mut moved: (BidirectionalIterator<(i32, Item)>, bool) = match ((((argument_4(
        LvalueRef::bind(&mut source),
    ))
    .as_ptr() as *mut Item)
        as *mut Item),)
    {
        (__tmp_12,) => (items).try_emplace((key), || {
            let mut __v: Item = ZeroInitialization::zero_init();
            Item::constructor_4(&raw mut __v, RvalueRef::bind(__tmp_12));
            __v
        }),
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (4))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (1)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (1)))
            as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(((&raw const (*(&mut moved as *const (BidirectionalIterator<(i32, Item)>, bool)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut bool))
            && (((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut moved
                    as *const (BidirectionalIterator<(i32, Item)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, Item)>)))
                    .bind_lvalue_const(),
            )
            .as_ptr() as *const (i32, Item)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut Item))
                .value)
                == (20)))
            && ((source.value) == (-1_i32))) as i32))
        != 0;
    let mut refs: Map<i32, (i32, RefItem)> = Map::new();
    let _dtor_refs = std::mem::DropGuard::new(&raw mut refs, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    key = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_14 = 5) as *mut i32),) {
            (__tmp_13,) => (refs).try_emplace((key), || {
                let mut __v: RefItem = ZeroInitialization::zero_init();
                RefItem::constructor_2(&raw mut __v, LvalueRef::bind(&mut counter), (*__tmp_13));
                __v
            }),
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = 0;
    let mut ref_hit: (BidirectionalIterator<(i32, RefItem)>, bool) = {
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        match (
            (((reference_5(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32) as *mut i32),
            (temporary!(__tmp_17 = 2) as *mut i32),
        ) {
            (__tmp_15, __tmp_16) => (refs).try_emplace((key), || {
                let mut __v: RefItem = ZeroInitialization::zero_init();
                RefItem::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_15), (*__tmp_16));
                __v
            }),
        }
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (5))
            && ((counter) == (5)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && (!(*(((&raw const (*(&mut ref_hit
                as *const (BidirectionalIterator<(i32, RefItem)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))) as i32))
        != 0;
    key.prefix_inc();
    let mut ref_new: (BidirectionalIterator<(i32, RefItem)>, bool) = {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        match (
            (((reference_5(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32) as *mut i32),
            (temporary!(__tmp_20 = 2) as *mut i32),
        ) {
            (__tmp_18, __tmp_19) => (refs).try_emplace((key), || {
                let mut __v: RefItem = ZeroInitialization::zero_init();
                RefItem::constructor_2(&raw mut __v, LvalueRef::bind(__tmp_18), (*__tmp_19));
                __v
            }),
        }
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (6))
            && ((counter) == (7)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (1)))
            && (*(((&raw const (*(&mut ref_new
                as *const (BidirectionalIterator<(i32, RefItem)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))) as i32))
        != 0;
    ok = ((ok as i32)
        & (((((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut ref_hit
                as *const (BidirectionalIterator<(i32, RefItem)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, RefItem)>)))
                .bind_lvalue_const(),
        )
        .as_ptr() as *const (i32, RefItem)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut RefItem))
            .value)
            == (5))
            && (((*(((&raw const (*(Indirection::indirection(
                (&mut (*(((&raw const (*(&mut ref_new
                    as *const (BidirectionalIterator<(i32, RefItem)>, bool)))
                    .0)
                    .bind_lvalue_const())
                .as_ptr() as *mut BidirectionalIterator<(i32, RefItem)>)))
                    .bind_lvalue_const(),
            )
            .as_ptr() as *const (i32, RefItem)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut RefItem))
                .value)
                == (7))) as i32))
        != 0;
    key = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2))
    };
    let mut temporary_hit: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_22: Item = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_22, Item::constructor_2(&raw mut __tmp_22, 30)) as *mut Item),) {
            (__tmp_21,) => (items).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_4(&raw mut __v, RvalueRef::bind(__tmp_21));
                __v
            }),
        }
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            && (!(*(((&raw const (*(&mut temporary_hit
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool)))) as i32))
        != 0;
    key.prefix_inc();
    key.prefix_inc();
    key.prefix_inc();
    let mut temporary_new: (BidirectionalIterator<(i32, Item)>, bool) = {
        temporary!(__tmp_24: Item = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_24, Item::constructor_2(&raw mut __tmp_24, 40)) as *mut Item),) {
            (__tmp_23,) => (items).try_emplace((key), || {
                let mut __v: Item = ZeroInitialization::zero_init();
                Item::constructor_4(&raw mut __v, RvalueRef::bind(__tmp_23));
                __v
            }),
        }
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (1)))
            && (*(((&raw const (*(&mut temporary_new
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut bool))) as i32))
        != 0;
    ok = ((ok as i32)
        & ((((*(((&raw const (*(Indirection::indirection(
            (&mut (*(((&raw const (*(&mut temporary_new
                as *const (BidirectionalIterator<(i32, Item)>, bool)))
                .0)
                .bind_lvalue_const())
            .as_ptr() as *mut BidirectionalIterator<(i32, Item)>)))
                .bind_lvalue_const(),
        )
        .as_ptr() as *const (i32, Item)))
            .1)
            .bind_lvalue_const())
        .as_ptr() as *mut Item))
            .value)
            == (40)) as i32))
        != 0;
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

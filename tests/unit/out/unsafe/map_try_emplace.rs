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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
            {
                let __args = (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_8))
                    .prefix_inc());
                (&raw mut __v).write(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut global_map_6)).try_emplace(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_7)),
                        || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
                    ),
                )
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
        temporary!(__tmp_0: *mut (i32, i32) = ZeroInitialization::zero_init());
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_8)) == (1))
            && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut global_hit_10)).1)))
            && (((*(*temporary!(
                __tmp_0,
                (&raw mut __tmp_0).write(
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
                                                        |result| if (post != 0) {
                                                            {
                                                                let __args = counter.postfix_inc();
                                                                (result).write((m).try_emplace(
                                                                    (key),
                                                                    || {
                                                                        map_emplace_constructed::<
                                                                            i32,
                                                                            CxxAllocator<(
                                                                                i32,
                                                                                i32,
                                                                            )>,
                                                                            _,
                                                                            _,
                                                                        >(
                                                                            __args
                                                                        )
                                                                    },
                                                                ))
                                                            };
                                                        } else {
                                                            {
                                                                let __args =
                                                                    (*counter.prefix_inc());
                                                                (result).write((m).try_emplace(
                                                                    (key),
                                                                    || {
                                                                        map_emplace_constructed::<
                                                                            i32,
                                                                            CxxAllocator<(
                                                                                i32,
                                                                                i32,
                                                                            )>,
                                                                            _,
                                                                            _,
                                                                        >(
                                                                            __args
                                                                        )
                                                                    },
                                                                ))
                                                            };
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
                                                        temporary!(__tmp_1: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
                                                        Cpp17EqualityComparable::is_equal(
                                                            (&mut (result).0).bind_lvalue_const(),
                                                            (temporary!(
                                                                __tmp_1,
                                                                (&raw mut __tmp_1)
                                                                    .write((m).find(&(key)))
                                                            ))
                                                            .bind_lvalue_const(),
                                                        )
                                                    };
                                                    ok = ((ok as i32) & (found as i32)) != 0;
                                                    {
                                                        temporary!(__tmp_2: *mut (i32, i32) = ZeroInitialization::zero_init());
                                                        ok = ((ok as i32)
                                                            & ((((*(*temporary!(
                                                                __tmp_2,
                                                                (&raw mut __tmp_2).write(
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
                                                        temporary!(__tmp_3: *mut (i32, i32) = ZeroInitialization::zero_init());
                                                        ok = ((ok as i32)
                                                            & ((((*(*temporary!(
                                                                __tmp_3,
                                                                (&raw mut __tmp_3).write(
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
    object!(items, (Map<i32, (i32, Item)>), |items| (items)
        .write(Map::new()));
    let mut key: i32 = 0;
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, Item)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (<RvalueRef<i32>>::bind(temporary!(__tmp_4 = 10)),);
                (&raw mut __v).write((items).try_emplace((key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
                }))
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
    object!(hit, ((BidirectionalIterator<(i32, Item)>, bool)), |hit| {
        let __args = (<LvalueRef<Item>>::bind(
            ((argument_4(LvalueRef::bind(&mut source))).as_ptr() as *mut Item),
        ),);
        (hit).write((items).try_emplace((key), || {
            map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
        }))
    });
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            as i32))
        != 0;
    {
        temporary!(__tmp_5: *mut (i32, Item) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((!((hit).1))
                && (((*(*temporary!(
                    __tmp_5,
                    (&raw mut __tmp_5).write(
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
        |move_hit| {
            let __args = (<RvalueRef<Item>>::bind(
                ((argument_4(LvalueRef::bind(&mut source))).as_ptr() as *mut Item),
            ),);
            (move_hit).write((items).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            }))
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
        |copied| {
            let __args = (<LvalueRef<Item>>::bind(
                ((argument_4(LvalueRef::bind(&mut source))).as_ptr() as *mut Item),
            ),);
            (copied).write((items).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            }))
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
        temporary!(__tmp_6: *mut (i32, Item) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((copied).1)
                && (((*(*temporary!(
                    __tmp_6,
                    (&raw mut __tmp_6).write(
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
        |moved| {
            let __args = (<RvalueRef<Item>>::bind(
                ((argument_4(LvalueRef::bind(&mut source))).as_ptr() as *mut Item),
            ),);
            (moved).write((items).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            }))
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
        temporary!(__tmp_7: *mut (i32, Item) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((((moved).1)
                && (((*(*temporary!(
                    __tmp_7,
                    (&raw mut __tmp_7).write(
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
        temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, RefItem)>, bool) =
                ZeroInitialization::zero_init();
            {
                let __args = (
                    <LvalueRef<i32>>::bind(&mut counter),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_8 = 5)),
                );
                (&raw mut __v).write((refs).try_emplace((key), || {
                    map_emplace_constructed::<RefItem, CxxAllocator<(i32, RefItem)>, _, _>(__args)
                }))
            };
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = 0;
    object!(
        ref_hit,
        ((BidirectionalIterator<(i32, RefItem)>, bool)),
        |ref_hit| {
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            {
                let __args = (
                    <LvalueRef<i32>>::bind(
                        ((reference_5(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32),
                    ),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_9 = 2)),
                );
                (ref_hit).write((refs).try_emplace((key), || {
                    map_emplace_constructed::<RefItem, CxxAllocator<(i32, RefItem)>, _, _>(__args)
                }))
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
            temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
            {
                let __args = (
                    <LvalueRef<i32>>::bind(
                        ((reference_5(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32),
                    ),
                    <RvalueRef<i32>>::bind(temporary!(__tmp_10 = 2)),
                );
                (ref_new).write((refs).try_emplace((key), || {
                    map_emplace_constructed::<RefItem, CxxAllocator<(i32, RefItem)>, _, _>(__args)
                }))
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
        temporary!(__tmp_11: *mut (i32, RefItem) = ZeroInitialization::zero_init());
        temporary!(__tmp_12: *mut (i32, RefItem) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & (((((*(*temporary!(
                __tmp_11,
                (&raw mut __tmp_11).write(
                    Indirection::indirection((&mut (ref_hit).0).bind_lvalue_const()).as_ptr()
                )
            )))
            .1
            .value)
                == (5))
                && (((*(*temporary!(
                    __tmp_12,
                    (&raw mut __tmp_12).write(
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
            temporary!(__tmp_13: Item = ZeroInitialization::zero_init());
            {
                let __args = (<RvalueRef<Item>>::bind(temporary!(
                    __tmp_13,
                    Item::constructor_2(&raw mut __tmp_13, 30)
                )),);
                (temporary_hit).write((items).try_emplace((key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
                }))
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
            temporary!(__tmp_14: Item = ZeroInitialization::zero_init());
            {
                let __args = (<RvalueRef<Item>>::bind(temporary!(
                    __tmp_14,
                    Item::constructor_2(&raw mut __tmp_14, 40)
                )),);
                (temporary_new).write((items).try_emplace((key), || {
                    map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
                }))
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
        temporary!(__tmp_15: *mut (i32, Item) = ZeroInitialization::zero_init());
        ok = ((ok as i32)
            & ((((*(*temporary!(
                __tmp_15,
                (&raw mut __tmp_15).write(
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
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Item
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Item::constructor_2(__p, (*args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (LvalueRef<Self>,), OrphanRuleMarker>
    for Item
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Item::constructor_3(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<(i32, Self)>, (RvalueRef<Self>,), OrphanRuleMarker>
    for Item
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Item::constructor_4(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, Self)>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for RefItem
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, Self)>>,
        p: *mut Self,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, Self)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            RefItem::constructor_2(__p, LvalueRef::bind(args_2), (*args_3));
            __p
        });
    }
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

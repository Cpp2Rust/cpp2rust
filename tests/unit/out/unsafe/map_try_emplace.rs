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
        (*(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_map_6)).subscript(
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_7)),
            || 0_i32,
        ))
        .as_ptr() as *mut i32)) = 10;
        0
    }
});
pub static mut global_hit_10: std::cell::LazyCell<(BidirectionalIterator<(i32, i32)>, bool)> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __args =
                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_8)).prefix_inc());
            (*std::cell::LazyCell::force_mut(&mut *&raw mut global_map_6)).try_emplace(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut global_key_7)),
                || map_emplace_constructed::<i32, CxxAllocator<(i32, i32)>, _, _>(__args),
            )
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
                                                    let _dtor_m = DestroyGuard::new(&raw mut m);
                                                    let mut size: i32 = 0;
                                                    {
                                                        let mut k: i32 = 0;
                                                        'loop_: while ((k) < (3)) {
                                                            'for_body: {
                                                                if (((subset) & ((1) << (k))) != 0)
                                                                {
                                                                    (*(((m)
                                                                        .subscript(&(k), || 0_i32))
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
                                                    ) = if (post != 0) {
                                                        {
                                                            let __args = counter.postfix_inc();
                                                            (m).try_emplace((key), || {
                                                                map_emplace_constructed::<
                                                                    i32,
                                                                    CxxAllocator<(i32, i32)>,
                                                                    _,
                                                                    _,
                                                                >(
                                                                    __args
                                                                )
                                                            })
                                                        }
                                                    } else {
                                                        {
                                                            let __args = (*counter.prefix_inc());
                                                            (m).try_emplace((key), || {
                                                                map_emplace_constructed::<
                                                                    i32,
                                                                    CxxAllocator<(i32, i32)>,
                                                                    _,
                                                                    _,
                                                                >(
                                                                    __args
                                                                )
                                                            })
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
                                                    let mut found: bool =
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
                                                            (&mut ((m).find(&(key))))
                                                                .bind_lvalue_const(),
                                                        );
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
    let _dtor_items = DestroyGuard::new(&raw mut items);
    let mut key: i32 = 0;
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        {
            let __args = (<RvalueRef<i32>>::bind(temporary!(__tmp_0 = 10)),);
            (items).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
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
    let mut hit: (BidirectionalIterator<(i32, Item)>, bool) = {
        let __args = (<LvalueRef<Item>>::bind(
            ((argument_4(LvalueRef::bind(&mut source))).as_ptr() as *mut Item),
        ),);
        (items).try_emplace((key), || {
            map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
        })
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
    let mut move_hit: (BidirectionalIterator<(i32, Item)>, bool) = {
        let __args = (<RvalueRef<Item>>::bind(
            ((argument_4(LvalueRef::bind(&mut source))).as_ptr() as *mut Item),
        ),);
        (items).try_emplace((key), || {
            map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
        })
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
    let mut copied: (BidirectionalIterator<(i32, Item)>, bool) = {
        let __args = (<LvalueRef<Item>>::bind(
            ((argument_4(LvalueRef::bind(&mut source))).as_ptr() as *mut Item),
        ),);
        (items).try_emplace((key), || {
            map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
        })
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
    let mut moved: (BidirectionalIterator<(i32, Item)>, bool) = {
        let __args = (<RvalueRef<Item>>::bind(
            ((argument_4(LvalueRef::bind(&mut source))).as_ptr() as *mut Item),
        ),);
        (items).try_emplace((key), || {
            map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
        })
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
    let _dtor_refs = DestroyGuard::new(&raw mut refs);
    key = 0;
    let mut counter: i32 = 0;
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(&mut counter),
                <RvalueRef<i32>>::bind(temporary!(__tmp_1 = 5)),
            );
            (refs).try_emplace((key), || {
                map_emplace_constructed::<RefItem, CxxAllocator<(i32, RefItem)>, _, _>(__args)
            })
        }
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = 0;
    let mut ref_hit: (BidirectionalIterator<(i32, RefItem)>, bool) = {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    ((reference_5(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_2 = 2)),
            );
            (refs).try_emplace((key), || {
                map_emplace_constructed::<RefItem, CxxAllocator<(i32, RefItem)>, _, _>(__args)
            })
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
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        {
            let __args = (
                <LvalueRef<i32>>::bind(
                    ((reference_5(LvalueRef::bind(&mut counter))).as_ptr() as *mut i32),
                ),
                <RvalueRef<i32>>::bind(temporary!(__tmp_3 = 2)),
            );
            (refs).try_emplace((key), || {
                map_emplace_constructed::<RefItem, CxxAllocator<(i32, RefItem)>, _, _>(__args)
            })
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
        temporary!(__tmp_4: Item = ZeroInitialization::zero_init());
        {
            let __args = (<RvalueRef<Item>>::bind(temporary!(
                __tmp_4,
                Item::constructor_2(&raw mut __tmp_4, 30)
            )),);
            (items).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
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
        temporary!(__tmp_5: Item = ZeroInitialization::zero_init());
        {
            let __args = (<RvalueRef<Item>>::bind(temporary!(
                __tmp_5,
                Item::constructor_2(&raw mut __tmp_5, 40)
            )),);
            (items).try_emplace((key), || {
                map_emplace_constructed::<Item, CxxAllocator<(i32, Item)>, _, _>(__args)
            })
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

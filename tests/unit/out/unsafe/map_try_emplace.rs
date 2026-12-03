extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut calls_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut made_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copies_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct Item {
    pub value: i32,
}
impl ConstructibleFromUnsafe<()> for Item {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).value).write(0);
    }
}
impl ConstructibleFromUnsafe<(i32,)> for Item {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)).prefix_inc();
    }
}
impl ConvertibleToUnsafe<Item> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for Item {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <Item as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Item> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for Item {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <Item as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<Item> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for Item {
    unsafe fn constructor(this: *mut Self, (other,): (LvalueRefUnsafe<Const<Item>>,)) {
        let other = (other.as_ptr() as *const Item);
        (&raw mut (*this).value).write((*other).value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for Item {}
impl ConvertibleToUnsafe<Item> for LvalueRefUnsafe<Const<Item>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<Self>,)> for Item {
    unsafe fn constructor(this: *mut Self, (other,): (RvalueRefUnsafe<Item>,)) {
        let other = (other.as_ptr() as *mut Item);
        (&raw mut (*this).value).write((*other).value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)).prefix_inc();
        (*other).value = -1_i32;
    }
}
impl MoveConstructibleUnsafe for Item {}
impl ConvertibleToUnsafe<Item> for RvalueRefUnsafe<Item> {}
impl Default for Item {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Item = <Item>::zero_init();
                <Item as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
pub unsafe fn argument_4(item: *mut Item) -> *mut Item {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return item;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RefItem {
    pub value: i32,
}
impl ConstructibleFromUnsafe<()> for RefItem {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).value).write(0);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<i32>, i32)> for RefItem {
    unsafe fn constructor(this: *mut Self, (counter, mut amount): (LvalueRefUnsafe<i32>, i32)) {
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
        unsafe {
            {
                let mut __v: RefItem = <RefItem>::zero_init();
                <RefItem as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            }
        }
    }
}
pub unsafe fn reference_5(counter: *mut i32) -> *mut i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)).prefix_inc();
    return counter;
}
pub static mut global_map_6: std::cell::LazyCell<UnsafeMap<i32, (i32, i32)>> =
    std::cell::LazyCell::new(|| unsafe { UnsafeMap::new() });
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
pub static mut global_hit_10: std::cell::LazyCell<(UnsafeBidirectionalIterator<(i32, i32)>, bool)> =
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
    let mut ok: bool = (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_counter_8))
        == (1))
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut global_hit_10)).1)))
        && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut global_hit_10))
            .0
            .iter_deref())
        .1) == (10));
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
                                                    let mut m: UnsafeMap<i32, (i32, i32)> =
                                                        UnsafeMap::new();
                                                    let mut size: i32 = 0;
                                                    {
                                                        let mut k: i32 = 0;
                                                        'loop_: while ((k) < (3)) {
                                                            'for_body: {
                                                                if (((subset) & ((1) << (k))) != 0)
                                                                {
                                                                    (*m.subscript(&k, || 0_i32)) =
                                                                        ((10) + (k));
                                                                    size.prefix_inc();
                                                                }
                                                            }
                                                            k.prefix_inc();
                                                        }
                                                    }
                                                    let mut counter: i32 = initial;
                                                    let mut result: (
                                                        UnsafeBidirectionalIterator<(i32, i32)>,
                                                        bool,
                                                    ) = {
                                                        let mut __tmp_3: i32;
                                                        if (post != 0) {
                                                            match (({
                                                                __tmp_3 = counter.postfix_inc();
                                                                &mut __tmp_3
                                                            }
                                                                as *mut i32),)
                                                            {
                                                                (__tmp_2,) => m
                                                                    .try_emplace(key, || {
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
                                                                (__tmp_4,) => m
                                                                    .try_emplace(key, || {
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
                                                        & ((((result.1) as i32) == (!(hit) as i32))
                                                            as i32))
                                                        != 0;
                                                    let mut found: bool =
                                                        WeaklyEqualityComparableWithUnsafe::equal(
                                                            &result.0,
                                                            &m.find(&key),
                                                        );
                                                    ok = ((ok as i32) & (found as i32)) != 0;
                                                    ok = ((ok as i32)
                                                        & ((((*result.0.iter_deref()).0) == (key))
                                                            as i32))
                                                        != 0;
                                                    ok = ((ok as i32)
                                                        & ((((*result.0.iter_deref()).1)
                                                            == (if hit {
                                                                ((10) + (key))
                                                            } else {
                                                                ((initial) + (!(post != 0) as i32))
                                                            }))
                                                            as i32))
                                                        != 0;
                                                    ok = ((ok as i32)
                                                        & (((m.len())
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
    let mut items: UnsafeMap<i32, (i32, Item)> = UnsafeMap::new();
    let mut key: i32 = 0;
    items.try_emplace(key, || {
        let mut __v: Item = <Item>::zero_init();
        <Item as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (10,));
        __v
    });
    object_unsafe!(source, Item, (i32,), (20,));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2))
    };
    let mut hit: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
        match (((unsafe { argument_4(&mut source) }) as *mut Item),) {
            (__tmp_6,) => items.try_emplace(key, || {
                let mut __v: Item = <Item>::zero_init();
                <Item as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Item>>,)>>::constructor(
                    &raw mut __v,
                    (LvalueRefUnsafe::bind(__tmp_6),),
                );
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
    ok = ((ok as i32) & (((!(hit.1)) && (((*hit.0.iter_deref()).1.value) == (10))) as i32)) != 0;
    let mut move_hit: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
        match (((unsafe { argument_4(&mut source) }) as *mut Item),) {
            (__tmp_7,) => items.try_emplace(key, || {
                let mut __v: Item = <Item>::zero_init();
                <Item as ConstructibleFromUnsafe<(RvalueRefUnsafe<Item>,)>>::constructor(
                    &raw mut __v,
                    (RvalueRefUnsafe::bind(__tmp_7),),
                );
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
    ok = ((ok as i32) & (((!(move_hit.1)) && ((source.value) == (20))) as i32)) != 0;
    key.prefix_inc();
    let mut copied: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
        match (((unsafe { argument_4(&mut source) }) as *mut Item),) {
            (__tmp_8,) => items.try_emplace(key, || {
                let mut __v: Item = <Item>::zero_init();
                <Item as ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Item>>,)>>::constructor(
                    &raw mut __v,
                    (LvalueRefUnsafe::bind(__tmp_8),),
                );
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
    ok = ((ok as i32) & (((copied.1) && (((*copied.0.iter_deref()).1.value) == (20))) as i32)) != 0;
    key.prefix_inc();
    let mut moved: (UnsafeBidirectionalIterator<(i32, Item)>, bool) =
        match (((unsafe { argument_4(&mut source) }) as *mut Item),) {
            (__tmp_9,) => items.try_emplace(key, || {
                let mut __v: Item = <Item>::zero_init();
                <Item as ConstructibleFromUnsafe<(RvalueRefUnsafe<Item>,)>>::constructor(
                    &raw mut __v,
                    (RvalueRefUnsafe::bind(__tmp_9),),
                );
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
        & ((((moved.1) && (((*moved.0.iter_deref()).1.value) == (20)))
            && ((source.value) == (-1_i32))) as i32))
        != 0;
    let mut refs: UnsafeMap<i32, (i32, RefItem)> = UnsafeMap::new();
    key = 0;
    let mut counter: i32 = 0;
    refs.try_emplace(key, || {
        let mut __v: RefItem = <RefItem>::zero_init();
        <RefItem as ConstructibleFromUnsafe<(LvalueRefUnsafe<i32>, i32)>>::constructor(
            &raw mut __v,
            (LvalueRefUnsafe::bind(&mut counter), 5),
        );
        __v
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = 0;
    let mut ref_hit: (UnsafeBidirectionalIterator<(i32, RefItem)>, bool) =
        match (((unsafe { reference_5(&mut counter) }) as *mut i32),) {
            (__tmp_10,) => refs.try_emplace(key, || {
                let mut __v: RefItem = <RefItem>::zero_init();
                <RefItem as ConstructibleFromUnsafe<(LvalueRefUnsafe<i32>, i32)>>::constructor(
                    &raw mut __v,
                    (LvalueRefUnsafe::bind(__tmp_10), 2),
                );
                __v
            }),
        };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (5))
            && ((counter) == (5)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (0)))
            && (!(ref_hit.1))) as i32))
        != 0;
    key.prefix_inc();
    let mut ref_new: (UnsafeBidirectionalIterator<(i32, RefItem)>, bool) =
        match (((unsafe { reference_5(&mut counter) }) as *mut i32),) {
            (__tmp_11,) => refs.try_emplace(key, || {
                let mut __v: RefItem = <RefItem>::zero_init();
                <RefItem as ConstructibleFromUnsafe<(LvalueRefUnsafe<i32>, i32)>>::constructor(
                    &raw mut __v,
                    (LvalueRefUnsafe::bind(__tmp_11), 2),
                );
                __v
            }),
        };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)) == (6))
            && ((counter) == (7)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (1)))
            && (ref_new.1)) as i32))
        != 0;
    ok = ((ok as i32)
        & (((((*ref_hit.0.iter_deref()).1.value) == (5))
            && (((*ref_new.0.iter_deref()).1.value) == (7))) as i32))
        != 0;
    key = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) = 0;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2))
    };
    let mut temporary_hit: (UnsafeBidirectionalIterator<(i32, Item)>, bool) = {
        let mut __tmp_13: Item = <Item>::zero_init();
        match (({
            <Item as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_13, (30,));
            &mut __tmp_13
        } as *mut Item),)
        {
            (__tmp_12,) => items.try_emplace(key, || {
                let mut __v: Item = <Item>::zero_init();
                <Item as ConstructibleFromUnsafe<(RvalueRefUnsafe<Item>,)>>::constructor(
                    &raw mut __v,
                    (RvalueRefUnsafe::bind(__tmp_12),),
                );
                __v
            }),
        }
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (0)))
            && (!(temporary_hit.1))) as i32))
        != 0;
    key.prefix_inc();
    key.prefix_inc();
    key.prefix_inc();
    let mut temporary_new: (UnsafeBidirectionalIterator<(i32, Item)>, bool) = {
        let mut __tmp_15: Item = <Item>::zero_init();
        match (({
            <Item as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __tmp_15, (40,));
            &mut __tmp_15
        } as *mut Item),)
        {
            (__tmp_14,) => items.try_emplace(key, || {
                let mut __v: Item = <Item>::zero_init();
                <Item as ConstructibleFromUnsafe<(RvalueRefUnsafe<Item>,)>>::constructor(
                    &raw mut __v,
                    (RvalueRefUnsafe::bind(__tmp_14),),
                );
                __v
            }),
        }
    };
    ok = ((ok as i32)
        & ((((((*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)) == (2))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)) == (0)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)) == (1)))
            && (temporary_new.1)) as i32))
        != 0;
    ok = ((ok as i32) & ((((*temporary_new.0.iter_deref()).1.value) == (40)) as i32)) != 0;
    (unsafe {
        libc::printf(
            c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
            (rows),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_0)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut made_1)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_2)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_3)),
        )
    });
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

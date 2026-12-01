extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    CopyConstructible,
    CopyAssignable,
    Swappable,
)]
#[byte_size(48)]
pub struct Elem {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    #[byte_size(16)]
    #[array_len(4)]
    pub hist: Box<[i32]>,
    #[offset(24)]
    #[byte_size(24)]
    pub coeffs: Vec<i16>,
}
impl MoveConstructible for Elem {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<Elem>) {
        field!((*this), id).write({ (*_a0.upgrade().deref()).id });
        field!((*this), hist).write(Box::new(std::array::from_fn::<_, 4, _>(|__i: usize| {
            (*_a0.upgrade().deref()).hist[(__i) as usize]
        })));
        field!((*this), coeffs).write(field!(_a0, coeffs).with_mut(std::mem::take));
    }
}
impl MoveAssignable for Elem {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<Elem>) -> Ptr<Elem> {
        field!((*this), id).write({ (*_a0.upgrade().deref()).id });
        {
            let mut __tmp_0 = { (array_field_ptr!((*this), hist)).to_any() };
            __tmp_0.memcpy(&(array_field_ptr!(_a0, hist)).to_any(), 16_usize);
            (__tmp_0).clone()
        };
        field!((*this), coeffs).with_mut(|__b0| {
            (*__b0) = field!(_a0, coeffs).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
impl Default for Elem {
    fn default() -> Self {
        {
            Elem {
                id: 0_i32,
                hist: (0..4).map(|_| 0_i32).collect::<Box<[i32]>>(),
                coeffs: Default::default(),
            }
        }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    CopyConstructible,
    CopyAssignable,
    Swappable,
)]
#[byte_size(88)]
pub struct State {
    #[offset(0)]
    pub count: i32,
    #[offset(4)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub grid: Box<[Box<[i32]>]>,
    #[offset(28)]
    #[byte_size(12)]
    #[array_len(3)]
    pub arr: Box<[i32]>,
    #[offset(40)]
    #[byte_size(24)]
    pub elems: Vec<Elem>,
    #[offset(64)]
    #[byte_size(24)]
    pub rows: Vec<Vec<i32>>,
}
impl MoveConstructible for State {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<State>) {
        field!((*this), count).write({ (*_a0.upgrade().deref()).count });
        field!((*this), grid).write(Box::new(std::array::from_fn::<_, 2, _>(|__i: usize| {
            Box::<[_]>::from(std::array::from_fn::<_, 3, _>(|__i2: usize| {
                (*_a0.upgrade().deref()).grid[(__i) as usize][(__i2) as usize]
            }))
        })));
        field!((*this), arr).write({
            let __v: Value<Box<[i32]>> =
                Rc::new(RefCell::new((0..3).map(|_| <i32>::zero_init()).collect()));
            let __p: Ptr<i32> = __v.decay();
            for __i in 0..3 {
                MoveConstructible::move_constructor(
                    &__p.offset(__i),
                    field_ref!(_a0, arr).decay().offset(__i),
                );
            }
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        field!((*this), elems).write(field!(_a0, elems).with_mut(std::mem::take));
        field!((*this), rows).write(field!(_a0, rows).with_mut(std::mem::take));
    }
}
impl MoveAssignable for State {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<State>) -> Ptr<State> {
        field!((*this), count).write({ (*_a0.upgrade().deref()).count });
        {
            let mut __tmp_1 = { (array_field_ptr!((*this), grid)).to_any() };
            __tmp_1.memcpy(&(array_field_ptr!(_a0, grid)).to_any(), 24_usize);
            (__tmp_1).clone()
        };
        {
            for __i in 0..3 {
                MoveAssignable::move_assign(
                    &field_ref!((*this), arr).as_pointer().decay().offset(__i),
                    field_ref!(_a0, arr).decay().offset(__i),
                );
            }
            field_ref!((*this), arr).as_pointer()
        };
        field!((*this), elems).with_mut(|__b0| {
            (*__b0) = field!(_a0, elems).with_mut(std::mem::take);
        });
        field!((*this), rows).with_mut(|__b0| {
            (*__b0) = field!(_a0, rows).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
impl Default for State {
    fn default() -> Self {
        {
            State {
                count: 0_i32,
                grid: (0..2)
                    .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
                    .collect::<Box<[Box<[i32]>]>>(),
                arr: Box::<[i32]>::from(std::array::from_fn::<_, 3, _>(|_| 0_i32)),
                elems: Default::default(),
                rows: Default::default(),
            }
        }
    }
}
pub fn sum_0(mut p: Ptr<i32>, mut n: i32) -> i32 {
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                s += (elem!(p, i).read());
            }
            i.prefix_inc();
        }
    }
    return s;
}
pub fn fill_1(mut s: Ptr<State>) {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < 3) {
                        'for_body: {
                            index!(index!(field!(s, grid), i), j).write(((i * 3) + j));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    elem!(field_ref!(s, arr).decay(), 1_usize).write(7);
    field!(s, elems).with_mut(|__v: &mut Vec<Elem>| __v.resize_with(3_usize, || <Elem>::default()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                field!(vec_elem!(s, elems, (i as usize)), id).write(i);
                index!(field!(vec_elem!(s, elems, (i as usize)), hist), i).write((10 * i));
                field!(vec_elem!(s, elems, (i as usize)), coeffs)
                    .with_mut(|__v: &mut Vec<i16>| __v.resize(4_usize, (i as i16)));
            }
            i.prefix_inc();
        }
    }
    {
        let __a1 = Vec::from([1, 2, 3]);
        field!(s, rows).with_mut(|__v: &mut Vec<Vec<i32>>| __v.push(__a1))
    };
}
thread_local!(
    pub static copies_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copy_assigns_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static move_assigns_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Destructible, Swappable)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl CopyConstructible for Counted {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<Counted>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copies_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveConstructible for Counted {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<Counted>) {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*moves_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl CopyAssignable for Counted {
    fn copy_assign(this: &Ptr<Self>, o: Ptr<Counted>) -> Ptr<Counted> {
        field!((*this), v).write(o.with(|__s| __s.v));
        (*copy_assigns_4.with(Value::clone).borrow_mut()).prefix_inc();
        return (*this).clone();
    }
}
impl MoveAssignable for Counted {
    fn move_assign(this: &Ptr<Self>, o: Ptr<Counted>) -> Ptr<Counted> {
        field!((*this), v).write(o.with(|__s| __s.v));
        field!(o, v).write(-1_i32);
        (*move_assigns_5.with(Value::clone).borrow_mut()).prefix_inc();
        return (*this).clone();
    }
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        let __src: Value<Counted> = Rc::new(RefCell::new(Counted { v: self.v.clone() }));
        let __v: Value<Counted> = Rc::new(RefCell::new(<Counted>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
impl Default for Counted {
    fn default() -> Self {
        { Counted { v: 0 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<State> = Rc::new(RefCell::new(<State>::default()));
    ({ fill_1((s.as_pointer())) });
    assert!(
        ({
            ((*s.borrow()).grid[(1) as usize][(2) as usize] == 5)
                && (({ sum_0(array_field_ptr!(s.as_pointer(), grid).offset(1).decay(), 3) }) == 12)
        })
    );
    assert!(((elem!(field_ref!(s.as_pointer(), arr).decay(), 1_usize).read()) == 7));
    let mut e: Ptr<Elem> = (field_ref!(s.as_pointer(), elems).decay().offset(2_usize));
    let mut h: Ptr<i32> = array_field_ptr!(e, hist);
    let mut c: Ptr<i16> = (field_ref!(e, coeffs).decay().offset(1_usize));
    let mut id: Ptr<i32> = (field_ptr!(
        field_ref!(s.as_pointer(), elems).decay().offset(1_usize),
        id
    ));
    {
        let mut k: i32 = 0;
        'loop_: while (k < 4) {
            'for_body: {
                {
                    elem!(h, k).with_mut(|__v| *__v = *__v + k)
                };
            }
            k.prefix_inc();
        }
    }
    c.write({ (((c.read()) as i32) + 5) as i16 });
    id.write(11);
    (*s.borrow_mut()).count = 3;
    assert!(
        (({
            sum_0(
                array_field_ptr!(
                    field_ref!(s.as_pointer(), elems).decay().offset(2_usize),
                    hist
                ),
                4,
            )
        }) == 26)
            && (((index!(
                field!(vec_elem!(s.as_pointer(), elems, 2_usize), coeffs),
                1_usize
            )
            .read()) as i32)
                == 7)
    );
    assert!(
        (vec_elem!(s.as_pointer(), elems, 1_usize).with(|__s| __s.id) == 11)
            && ({ h.offset((3) as isize) } == {
                (array_field_ptr!(
                    field_ref!(s.as_pointer(), elems).decay().offset(2_usize),
                    hist
                )
                .offset((3) as isize))
            })
    );
    let mut row: Ptr<i32> = (field_ref!(s.as_pointer(), rows)
        .decay()
        .offset(0_usize)
        .decay()
        .offset(0_usize));
    elem!(row, 2).write(9);
    assert!(((index!(vec_elem!(s.as_pointer(), rows, 0_usize), 2_usize).read()) == 9));
    let t: Value<State> = Rc::new(RefCell::new((*s.borrow()).clone()));
    index!(field!(vec_elem!(t.as_pointer(), elems, 2_usize), hist), 0).write(100);
    (*t.borrow_mut()).grid[(0) as usize][(0) as usize] = 100;
    index!(vec_elem!(t.as_pointer(), rows, 0_usize), 0_usize).write(100);
    assert!(
        ({
            (((index!(field!(vec_elem!(s.as_pointer(), elems, 2_usize), hist), 0).read()) == 0)
                && ((*s.borrow()).grid[(0) as usize][(0) as usize] == 0))
                && ((index!(vec_elem!(s.as_pointer(), rows, 0_usize), 0_usize).read()) == 1)
        })
    );
    assert!(
        (((index!(
            field!(vec_elem!(t.as_pointer(), elems, 2_usize), coeffs),
            1_usize
        )
        .read()) as i32)
            == 7)
    );
    let mut p: Ptr<State> = (t.as_pointer());
    index!(field!(vec_elem!(p, elems, 0_usize), hist), 3).write({
        ({ (*p.upgrade().deref()).grid[(1) as usize][(1) as usize] } + {
            (elem!(field_ref!(p, arr).decay(), 1_usize).read())
        })
    });
    assert!(((index!(field!(vec_elem!(t.as_pointer(), elems, 0_usize), hist), 3).read()) == 11));
    {
        let a0_clone = (*vec_elem!(p, elems, 2_usize).upgrade().deref()).clone();
        field!(p, elems).with_mut(|__v: &mut Vec<Elem>| __v.push(a0_clone))
    };
    assert!(
        ({
            ((*p.upgrade().deref()).elems.len() == 4_usize)
                && ((index!(field!(vec_elem!(p, elems, 3_usize), hist), 0).read()) == 100)
        })
    );
    let elems: Value<Vec<Elem>> =
        Rc::new(RefCell::new(Vec::from_fn(2_usize, |_| <Elem>::default())));
    let mut first: Ptr<Elem> = (elems.decay().offset(0_usize));
    (*elems.borrow_mut())[1_usize]
        .coeffs
        .resize_with(2_usize, || 0_i16);
    vec_elem!(elems.decay().offset(1_usize), coeffs, 1_usize).write(4_i16);
    array_elem!(elems.decay().offset(1_usize), hist, 2)
        .write((((vec_elem!(elems.decay().offset(1_usize), coeffs, 1_usize).read()) as i32) + 1));
    assert!(
        ((array_elem!(elems.decay().offset(1_usize), hist, 2).read()) == 5)
            && ((array_elem!(first, hist, 2).read()) == 0)
    );
    let moved: Value<State> = Rc::new(RefCell::new({
        let __v: Value<State> = Rc::new(RefCell::new(<State>::zero_init()));
        MoveConstructible::move_constructor(&__v.as_pointer(), { t.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        ({
            ((*moved.borrow()).grid[(0) as usize][(0) as usize] == 100)
                && ((*moved.borrow()).grid[(1) as usize][(2) as usize] == 5)
        })
    );
    assert!(
        ({
            (((*moved.borrow()).elems.len() == 4_usize) && ((*t.borrow()).elems.is_empty()))
                && ((*t.borrow()).rows.is_empty())
        })
    );
    assert!(
        ((elem!(field_ref!(moved.as_pointer(), arr).decay(), 1_usize).read()) == 7)
            && ((elem!(field_ref!(t.as_pointer(), arr).decay(), 1_usize).read()) == 7)
    );
    let assigned: Value<State> = Rc::new(RefCell::new(<State>::default()));
    ({ MoveAssignable::move_assign(&assigned.as_pointer(), moved.as_pointer()) });
    assert!(
        ({
            ((*assigned.borrow()).grid[(0) as usize][(0) as usize] == 100)
                && ((*assigned.borrow()).grid[(1) as usize][(1) as usize] == 4)
        })
    );
    assert!(
        ({
            (((index!(
                field!(vec_elem!(assigned.as_pointer(), elems, 2_usize), coeffs),
                1_usize
            )
            .read()) as i32)
                == 7)
                && ((*moved.borrow()).elems.is_empty())
        })
    );
    assert!(
        ((elem!(field_ref!(assigned.as_pointer(), arr).decay(), 1_usize).read()) == 7)
            && ((elem!(field_ref!(moved.as_pointer(), arr).decay(), 1_usize).read()) == 7)
    );
    let ca: Value<Box<[Counted]>> =
        Rc::new(RefCell::new(Box::<[Counted]>::from(std::array::from_fn::<
            _,
            3,
            _,
        >(|_| {
            <Counted>::default()
        }))));
    (*ca.borrow_mut())[1_usize].v = 5;
    let cb: Value<Box<[Counted]>> = Rc::new(RefCell::new({
        let __v: Value<Box<[Counted]>> = Rc::new(RefCell::new(
            (0..3).map(|_| <Counted>::zero_init()).collect(),
        ));
        let __p: Ptr<Counted> = __v.decay();
        for __i in 0..3 {
            MoveConstructible::move_constructor(&__p.offset(__i), ca.decay().offset(__i));
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        (((moves_3.with(|rc| *rc.borrow()) == 3) && (copies_2.with(|rc| *rc.borrow()) == 0))
            && ({ (*cb.borrow())[1_usize].v } == 5))
            && ({ (*ca.borrow())[1_usize].v } == -1_i32)
    );
    let cc: Value<Box<[Counted]>> = Rc::new(RefCell::new(
        (0..3).map(|__i| cb.decay().read_at(__i)).collect(),
    ));
    assert!(
        ((copies_2.with(|rc| *rc.borrow()) == 3) && ({ (*cc.borrow())[1_usize].v } == 5))
            && ({ (*cb.borrow())[1_usize].v } == 5)
    );
    assert!((3 == 3_usize));
    (*cc.borrow_mut())[2_usize].v = 8;
    {
        for __i in 0..3 {
            CopyAssignable::copy_assign(
                &cb.as_pointer().decay().offset(__i),
                cc.decay().offset(__i),
            );
        }
        cb.as_pointer()
    };
    assert!(
        ((copy_assigns_4.with(|rc| *rc.borrow()) == 3)
            && (move_assigns_5.with(|rc| *rc.borrow()) == 0))
            && ({ (*cb.borrow())[2_usize].v } == 8)
    );
    {
        for __i in 0..3 {
            MoveAssignable::move_assign(
                &ca.as_pointer().decay().offset(__i),
                cb.decay().offset(__i),
            );
        }
        ca.as_pointer()
    };
    assert!(
        ((move_assigns_5.with(|rc| *rc.borrow()) == 3) && ({ (*ca.borrow())[2_usize].v } == 8))
            && ({ (*cb.borrow())[2_usize].v } == -1_i32)
    );
    assert!(
        ((moves_3.with(|rc| *rc.borrow()) == 3) && (copies_2.with(|rc| *rc.borrow()) == 3))
            && (copy_assigns_4.with(|rc| *rc.borrow()) == 3)
    );
    let va: Value<Box<[Vec<i32>]>> = Rc::new(RefCell::new(Box::<[Vec<i32>]>::from(
        std::array::from_fn::<_, 2, _>(|_| Default::default()),
    )));
    {
        let __a1 = 1;
        elem!(va.decay(), 0_usize).with_mut(|__v: &mut Vec<i32>| __v.push(__a1))
    };
    let vb: Value<Box<[Vec<i32>]>> = Rc::new(RefCell::new({
        let __v: Value<Box<[Vec<i32>]>> = Rc::new(RefCell::new(
            (0..2).map(|_| <Vec<i32>>::zero_init()).collect(),
        ));
        let __p: Ptr<Vec<i32>> = __v.decay();
        for __i in 0..2 {
            MoveConstructible::move_constructor(&__p.offset(__i), va.decay().offset(__i));
        }
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        ({
            ((*vb.decay().offset(0_usize).upgrade().deref()).len() == 1_usize)
                && ((*va.decay().offset(0_usize).upgrade().deref()).is_empty())
        })
    );
    let vc: Value<Box<[Vec<i32>]>> = Rc::new(RefCell::new(Box::<[Vec<i32>]>::from(
        std::array::from_fn::<_, 2, _>(|_| Default::default()),
    )));
    {
        for __i in 0..2 {
            MoveAssignable::move_assign(
                &vc.as_pointer().decay().offset(__i),
                vb.decay().offset(__i),
            );
        }
        vc.as_pointer()
    };
    assert!(
        ({
            ((*vc.decay().offset(0_usize).upgrade().deref()).len() == 1_usize)
                && ((*vb.decay().offset(0_usize).upgrade().deref()).is_empty())
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_2.with(|_| ());
    let _ = moves_3.with(|_| ());
    let _ = copy_assigns_4.with(|_| ());
    let _ = move_assigns_5.with(|_| ());
}

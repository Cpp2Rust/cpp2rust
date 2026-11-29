extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg)]
#[byte_size(12)]
pub struct Inner {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(8)]
    pub name: Box<[i8]>,
}
impl Default for Inner {
    fn default() -> Self {
        {
            Inner {
                a: 0_i32,
                name: (0..8).map(|_| 0_i8).collect::<Box<[i8]>>(),
            }
        }
    }
}
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Default)]
#[byte_size(8)]
pub struct Header {
    #[offset(0)]
    pub tag: i32,
    #[offset(4)]
    pub size: i16,
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, MoveAssign)]
#[byte_size(104)]
pub struct Outer {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    #[byte_size(12)]
    pub inner: Inner,
    #[offset(16)]
    #[byte_size(36)]
    #[array_len(3)]
    pub items: Box<[Inner]>,
    #[offset(56)]
    #[byte_size(24)]
    pub v: Vec<i32>,
    #[offset(80)]
    #[byte_size(8)]
    pub cursor: Ptr<i32>,
    #[offset(88)]
    #[byte_size(16)]
    #[array_len(4)]
    pub buf: Box<[i32]>,
}
impl Default for Outer {
    fn default() -> Self {
        {
            Outer {
                x: 0_i32,
                inner: <Inner>::default(),
                items: (0..3).map(|_| <Inner>::default()).collect::<Box<[Inner]>>(),
                v: Default::default(),
                cursor: Ptr::<i32>::null(),
                buf: (0..4).map(|_| 0_i32).collect::<Box<[i32]>>(),
            }
        }
    }
}
pub fn set_0(mut p: Ptr<i32>, mut value: i32) {
    p.write({ value });
}
pub fn bump_1(mut o: Ptr<Outer>) -> i32 {
    field!(o, x).with_mut(|__v| __v.postfix_inc());
    return 1;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let o: Value<Outer> = Rc::new(RefCell::new(<Outer>::default()));
    (*o.borrow_mut()).x = 1;
    let mut px: Ptr<i32> = (field_ptr!(o.as_pointer(), x));
    px.write(2);
    assert!(({ ({ (*o.borrow()).x } == 2) }));
    let mut pa: Ptr<i32> = (field_ptr!(field_ptr!(o.as_pointer(), inner), a));
    ({
        let _p: Ptr<i32> = (pa).clone();
        set_0(_p, 3)
    });
    assert!(({ ({ (*o.borrow()).inner.a } == 3) }));
    let mut pi: Ptr<i32> = (field_ptr!(
        array_field_ptr!(o.as_pointer(), items).offset((1) as isize),
        a
    ));
    pi.write(4);
    assert!((array_elem!(o.as_pointer(), items, 1).with(|__s| __s.a) == 4));
    assert!(
        ({
            (field_ptr!(
                array_field_ptr!(o.as_pointer(), items).offset((0) as isize),
                a
            ))
        } != { (pi).clone() })
    );
    let mut name: Ptr<i8> = array_field_ptr!(field_ptr!(o.as_pointer(), inner), name);
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                elem!(name, i).write({ (((('a' as i8) as i32) + i) as i8) });
            }
            i.prefix_inc();
        }
    }
    assert!(
        (array_field_ptr!(field_ptr!(o.as_pointer(), inner), name)
            .to_c_string_iterator()
            .count()
            == 3_usize)
    );
    assert!(
        ({ name.offset((3) as isize) } == {
            (array_field_ptr!(field_ptr!(o.as_pointer(), inner), name).offset((3) as isize))
        })
    );
    (*o.borrow_mut()).cursor = { (array_field_ptr!(o.as_pointer(), buf).offset((1) as isize)) };
    { (*o.borrow()).cursor.clone() }.write(5);
    {
        { (*o.borrow_mut()).cursor.postfix_inc() }.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ({
            ((array_elem!(o.as_pointer(), buf, 1).read()) == 6)
                && ({ { (*o.borrow()).cursor.clone() } } == {
                    (array_field_ptr!(o.as_pointer(), buf).offset((2) as isize))
                })
        })
    );
    (*o.borrow_mut()).x = 0;
    let mut first: i32 = ({ OuterImpl::next(&o.as_pointer()) });
    assert!(({ (first == 0) && ({ (*o.borrow()).x } == 1) }));
    let __rhs = ({ (*o.borrow()).inner.a } + ({ bump_1((o.as_pointer())) }));
    (*o.borrow_mut()).x = __rhs;
    assert!(({ ({ (*o.borrow()).x } == 4) }));
    ({
        let _k: i32 = { (*o.borrow()).inner.a };
        OuterImpl::push(&o.as_pointer(), _k)
    });
    assert!(
        ({
            ((*o.borrow()).v.len() == 1_usize)
                && ((vec_elem!(o.as_pointer(), v, 0_usize).read()) == 7)
        })
    );
    assert!((({ OuterImpl::sum(&o.as_pointer(),) }) == 7));
    let y: Value<i32> = Rc::new(RefCell::new(0));
    {
        let mut __tmp_2 = {
            (field_ptr!(
                array_field_ptr!(o.as_pointer(), items).offset((2) as isize),
                a
            ))
            .to_any()
        };
        __tmp_2.memcpy(
            &(field_ptr!(
                array_field_ptr!(o.as_pointer(), items).offset((1) as isize),
                a
            ))
            .to_any(),
            ::std::mem::size_of::<i32>(),
        );
        (__tmp_2).clone()
    };
    {
        let mut __tmp_3 = { (y.as_pointer()).to_any() };
        __tmp_3.memcpy(
            &(field_ptr!(
                array_field_ptr!(o.as_pointer(), items).offset((2) as isize),
                a
            ))
            .to_any(),
            ::std::mem::size_of::<i32>(),
        );
        (__tmp_3).clone()
    };
    assert!(({ ((*y.borrow()) == 4) }));
    let bytes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([0_u8; 8])));
    let mut view: Ptr<Header> = bytes.decay().reinterpret_cast::<Header>();
    field!(view, tag).write(16909060);
    assert!(
        ({
            (((*bytes.borrow())[(0) as usize] as i32) == 4)
                || (((*bytes.borrow())[(3) as usize] as i32) == 4)
        })
    );
    ({ set_0((field_ptr!(view, tag)), 0) });
    assert!(
        ({
            (((*bytes.borrow())[(0) as usize] as i32) == 0)
                && (((*bytes.borrow())[(3) as usize] as i32) == 0)
        })
    );
    field!(view, size).write(1_i16);
    assert!(
        ({
            ((((*bytes.borrow())[(4) as usize] as i32) + ((*bytes.borrow())[(5) as usize] as i32))
                == 1)
        })
    );
    return 0;
}
pub trait OuterImpl {
    fn next(&self) -> i32;
    fn sum(&self) -> i32;
    fn push(&self, k: i32);
    fn move_from(&self, _a0: Ptr<Outer>);
    fn move_assign(&self, _a0: Ptr<Outer>) -> Ptr<Outer>;
}
impl OuterImpl for Ptr<Outer> {
    fn next(&self) -> i32 {
        return (array_elem!(
            (*self),
            buf,
            field!((*self), x).with_mut(|__v| __v.postfix_inc())
        )
        .read());
    }
    fn sum(&self) -> i32 {
        return ((*self).with(|__s| __s.x) + (*self).with(|__s| __s.inner.a));
    }
    fn push(&self, mut k: i32) {
        {
            let __a1 = (k + (*self).with(|__s| __s.x));
            field!((*self), v).with_mut(|__v: &mut Vec<i32>| __v.push(__a1))
        };
    }
    fn move_from(&self, _a0: Ptr<Outer>) {
        {
            let __f = { (*_a0.upgrade().deref()).x };
            self.with_mut(|__s| __s.x = __f);
        }
        {
            let __f = { (*_a0.upgrade().deref()).inner.clone() };
            self.with_mut(|__s| __s.inner = __f);
        }
        {
            let __f = Box::new(std::array::from_fn::<_, 3, _>(|__i: usize| {
                ((*_a0.upgrade().deref()).items[(__i) as usize]).clone()
            }));
            self.with_mut(|__s| __s.items = __f);
        }
        {
            let __f = field!(_a0, v).with_mut(std::mem::take);
            self.with_mut(|__s| __s.v = __f);
        }
        {
            let __f = { (*_a0.upgrade().deref()).cursor.clone() };
            self.with_mut(|__s| __s.cursor = __f);
        }
        {
            let __f = Box::new(std::array::from_fn::<_, 4, _>(|__i: usize| {
                (*_a0.upgrade().deref()).buf[(__i) as usize]
            }));
            self.with_mut(|__s| __s.buf = __f);
        }
    }
    fn move_assign(&self, _a0: Ptr<Outer>) -> Ptr<Outer> {
        field!((*self), x).write({ { (*_a0.upgrade().deref()).x } });
        field!((*self), inner).write({ { (*_a0.upgrade().deref()).inner.clone() } });
        {
            let mut __tmp_0 = { (array_field_ptr!((*self), items)).to_any() };
            __tmp_0.memcpy(&(array_field_ptr!(_a0, items)).to_any(), 36_usize);
            (__tmp_0).clone()
        };
        field!((*self), v).with_mut(|__b0| {
            (*__b0) = field!(_a0, v).with_mut(std::mem::take);
        });
        field!((*self), cursor).write({ { (*_a0.upgrade().deref()).cursor.clone() } });
        {
            let mut __tmp_1 = { (array_field_ptr!((*self), buf)).to_any() };
            __tmp_1.memcpy(&(array_field_ptr!(_a0, buf)).to_any(), 16_usize);
            (__tmp_1).clone()
        };
        return (*self).clone();
    }
}
pub fn __cpp2rust_init_globals() {}

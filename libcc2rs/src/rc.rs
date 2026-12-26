// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{CChar, PostfixDec, PostfixInc, PrefixDec, PrefixInc};
use std::any::{Any, TypeId};

use std::{
    cell::{Ref, RefCell, RefMut},
    fmt,
    ops::Sub,
    rc::{Rc, Weak},
};

use crate::escape;
use crate::field::Root;
use crate::reinterpret::{ByteRepr, OriginalAlloc, with_scratch};
use crate::type_traits::DecayT;

pub type Value<T> = Rc<RefCell<T>>;

impl<T: crate::IsNothrowMoveConstructible> crate::IsNothrowMoveConstructible for Value<T> {
    type Type = T::Type;
}

impl<T: crate::IsCopyConstructible> crate::IsCopyConstructible for Value<T> {
    type Type = T::Type;
}

// The allocation that holds a nested container, which a Nested pointer
// borrows the container from. It is either a Value, or the struct that holds
// the container in a field.
pub enum SliceRoot {
    Alloc(Rc<dyn Any>),
    Field(Rc<dyn Root>),
}

impl SliceRoot {
    #[inline]
    pub(crate) fn alloc<C: 'static>(&self) -> &RefCell<C> {
        match self {
            SliceRoot::Alloc(rc) => rc.downcast_ref().unwrap(),
            SliceRoot::Field(_) => unreachable!(),
        }
    }

    #[inline]
    pub(crate) fn field(&self) -> &dyn Root {
        match self {
            SliceRoot::Field(root) => &**root,
            SliceRoot::Alloc(_) => unreachable!(),
        }
    }
}

// The containers that pointers point into the elements of.
pub trait Elems<T>: AsRef<[T]> + AsMut<[T]> {
    // Whether the elements are in the memory of the container, as those of an
    // array are, unlike those of a vector, which are in a buffer of their own.
    const INLINE: bool = true;
    // The number of elements that the buffer of the elements can hold.
    fn capacity(&self) -> usize {
        self.as_ref().len()
    }
    // Where the elements of the container that `ptr` points to are, for the
    // containers that pointers point to.
    fn elem_storage(_ptr: &Ptr<Self>) -> ElemStorage
    where
        Self: ByteRepr + Sized,
    {
        unreachable!()
    }
}

impl<T> Elems<T> for [T] {}

// The elements of an array are where the pointer to it points.
impl<T: ByteRepr> Elems<T> for Box<[T]> {
    fn elem_storage(ptr: &Ptr<Self>) -> ElemStorage
    where
        Self: ByteRepr + Sized,
    {
        ptr.array_storage()
    }
}

impl<T> Elems<T> for Vec<T> {
    const INLINE: bool = false;
    fn capacity(&self) -> usize {
        Vec::capacity(self)
    }
    fn elem_storage(ptr: &Ptr<Self>) -> ElemStorage
    where
        Self: ByteRepr + Sized,
    {
        let root = ptr.slice_root();
        ElemStorage::own(&*ptr.borrow_in(&root))
    }
}

// Where the elements of a container are in C, for the integers that pointers
// to them are cast to (see escape.rs).
#[doc(hidden)]
pub enum ElemStorage {
    // In the memory of the storage, from a byte offset in it, as those of an
    // array field are.
    In(OriginalAlloc, usize),
    // In a buffer of their own, as those of a vector are: the address of the
    // buffer, which identifies them, and the number of elements it can hold.
    Own(usize, usize),
}

impl ElemStorage {
    pub(crate) fn own<T, C: Elems<T> + ?Sized>(elems: &C) -> Self {
        ElemStorage::Own(elems.as_ref().as_ptr() as usize, elems.capacity())
    }

    // The place of the first element of a buffer.
    pub(crate) fn buffer_place(self) -> Place {
        match self {
            ElemStorage::Own(buffer, _) => Place::Value(buffer, 0),
            ElemStorage::In(..) => unreachable!(),
        }
    }
}

// The array or vector that a Nested pointer points into. It is borrowed from
// its root, which keeps it alive meanwhile, or its elements are accessed
// directly with with_elem, which is faster.
pub trait SliceParent<T> {
    fn root(&self) -> SliceRoot;
    fn elem_storage(&self) -> ElemStorage;
    fn borrow_slice<'a>(&self, root: &'a SliceRoot) -> Ref<'a, [T]>;
    fn borrow_slice_mut<'a>(&self, root: &'a SliceRoot) -> RefMut<'a, [T]>;
    // The place of the first element.
    fn place(&self) -> Place;
    // The pointer to the container, if it is an array that has one.
    fn array(&self) -> Option<Ptr<Box<[T]>>> {
        None
    }

    // Calls `f` with element `idx`.
    fn with_elem(&self, idx: usize, f: &mut dyn FnMut(&T)) {
        let root = self.root();
        f(&self.borrow_slice(&root)[idx])
    }

    fn with_elem_mut(&self, idx: usize, f: &mut dyn FnMut(&mut T)) {
        let root = self.root();
        f(&mut self.borrow_slice_mut(&root)[idx])
    }
}

// The container that a pointer points to is the parent of the pointers to
// its elements.
impl<T, C> SliceParent<T> for Ptr<C>
where
    T: 'static,
    C: Elems<T> + ByteRepr,
{
    fn root(&self) -> SliceRoot {
        self.slice_root()
    }

    fn elem_storage(&self) -> ElemStorage {
        C::elem_storage(self)
    }

    #[inline]
    fn borrow_slice<'a>(&self, root: &'a SliceRoot) -> Ref<'a, [T]> {
        Ref::map(self.borrow_in(root), |c| c.as_ref())
    }

    #[inline]
    fn borrow_slice_mut<'a>(&self, root: &'a SliceRoot) -> RefMut<'a, [T]> {
        RefMut::map(self.borrow_in_mut(root), |c| c.as_mut())
    }

    fn place(&self) -> Place {
        if C::INLINE {
            Ptr::place(self)
        } else {
            C::elem_storage(self).buffer_place()
        }
    }

    fn array(&self) -> Option<Ptr<Box<[T]>>> {
        (self as &dyn Any).downcast_ref().cloned()
    }
}

impl<T: 'static> Ptr<T> {
    // The allocation that the pointer points into, which borrow_in borrows the
    // object from. These are not inlined into the parents of Nested pointers.
    #[inline(never)]
    pub(crate) fn slice_root(&self) -> SliceRoot {
        match &self.kind {
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                SliceRoot::Alloc(upgrade(weak) as Rc<dyn Any>)
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => {
                SliceRoot::Alloc(upgrade(weak) as Rc<dyn Any>)
            }
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => {
                SliceRoot::Alloc(upgrade(weak) as Rc<dyn Any>)
            }
            PtrKind::Field(root, ..) => SliceRoot::Field(upgrade(root)),
            PtrKind::Nested(parent) => parent.root(),
            PtrKind::Null => null_deref(),
            PtrKind::Reinterpreted(_) => panic!("reinterpreted memory has no nested objects"),
            PtrKind::Address(_) => escape::invalid(self.offset),
        }
    }

    // Borrows the object that the pointer points to from `root`, its
    // slice_root().
    #[inline(never)]
    pub(crate) fn borrow_in<'a>(&self, root: &'a SliceRoot) -> Ref<'a, T> {
        let offset = self.offset;
        match &self.kind {
            PtrKind::StackSingle(_) | PtrKind::HeapSingle(_) => {
                check_single(offset);
                root.alloc::<T>().borrow()
            }
            PtrKind::StackVec(_) | PtrKind::HeapVec(_) => {
                Ref::map(root.alloc::<Vec<T>>().borrow(), |v| &v[offset])
            }
            PtrKind::StackArray(_) | PtrKind::HeapArray(_) => {
                Ref::map(root.alloc::<Box<[T]>>().borrow(), |a| &a[offset])
            }
            PtrKind::Field(_, _, FieldShape::Single) => {
                Ptr::<T>::borrow_field(root.field(), offset)
            }
            PtrKind::Field(_, field, shape) => {
                Self::borrow_field_elem(root.field(), *field, *shape, offset)
            }
            PtrKind::Nested(parent) => Ref::map(parent.borrow_slice(root), |s| &s[offset]),
            PtrKind::Null | PtrKind::Reinterpreted(_) | PtrKind::Address(_) => unreachable!(),
        }
    }

    #[inline(never)]
    pub(crate) fn borrow_in_mut<'a>(&self, root: &'a SliceRoot) -> RefMut<'a, T> {
        let offset = self.offset;
        match &self.kind {
            PtrKind::StackSingle(_) | PtrKind::HeapSingle(_) => {
                check_single(offset);
                root.alloc::<T>().borrow_mut()
            }
            PtrKind::StackVec(_) | PtrKind::HeapVec(_) => {
                RefMut::map(root.alloc::<Vec<T>>().borrow_mut(), |v| &mut v[offset])
            }
            PtrKind::StackArray(_) | PtrKind::HeapArray(_) => {
                RefMut::map(root.alloc::<Box<[T]>>().borrow_mut(), |a| &mut a[offset])
            }
            PtrKind::Field(_, _, FieldShape::Single) => {
                Ptr::<T>::borrow_field_mut(root.field(), offset)
            }
            PtrKind::Field(_, field, shape) => {
                Self::borrow_field_elem_mut(root.field(), *field, *shape, offset)
            }
            PtrKind::Nested(parent) => {
                RefMut::map(parent.borrow_slice_mut(root), |s| &mut s[offset])
            }
            PtrKind::Null | PtrKind::Reinterpreted(_) | PtrKind::Address(_) => unreachable!(),
        }
    }
}

pub(crate) struct ReinterpretedView {
    // Pointer to the source of reinterpret
    pub(crate) alloc: OriginalAlloc,
    // C++ size of the reinterpreted view
    elem_byte_size: usize,
}

#[derive(Default)]
pub(crate) enum PtrKind<T> {
    #[default]
    Null,
    // Variants with the same payload are kept adjacent so that matches on
    // Stack*/Heap* pairs compile to range checks rather than jump tables.
    StackSingle(Weak<RefCell<T>>),
    HeapSingle(Weak<RefCell<T>>),
    StackArray(Weak<RefCell<Box<[T]>>>),
    HeapArray(Weak<RefCell<Box<[T]>>>),
    StackVec(Weak<RefCell<Vec<T>>>),
    HeapVec(Weak<RefCell<Vec<T>>>),
    Nested(Rc<dyn SliceParent<T>>),
    // A field of a struct, or an element of an array or vector field (see
    // FieldShape). The u32 and the shape fit in the padding of the tag, which
    // limits the byte offset of an array or vector field to 4 GiB.
    Field(Weak<dyn Root>, u32, FieldShape),
    Reinterpreted(Rc<ReinterpretedView>),
    // A pointer cast from an integer that is in no live object (see
    // escape.rs), e.g., a sentinel, or an integer kept in a void*, whose
    // address is the offset of the pointer. It moves by the byte size of T,
    // which it holds, and it can't be accessed.
    Address(u32),
}

// The place of a pointer in the order of pointers, by which pointers of
// different forms are compared: the address of the Value that it points into,
// or of the buffer of a vector that is not a Value, e.g., a vector field, as
// pointers into different ones are ordered, and its byte offset in the C
// layout of the Value or buffer. Null is before the pointers that hold only an
// address, which are in no object, and which are before those into objects.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Place {
    Null,
    Address(usize),
    Value(usize, usize),
}

impl Place {
    // The place of byte `offset` of the Value.
    pub(crate) fn in_value<A: ?Sized>(value: &Weak<A>, offset: usize) -> Self {
        Place::Value(value.as_ptr() as *const () as usize, offset)
    }

    pub(crate) fn offset(self, bytes: usize) -> Self {
        match self {
            Place::Value(value, offset) => Place::Value(value, offset.wrapping_add(bytes)),
            Place::Null | Place::Address(_) => unreachable!(),
        }
    }
}

// The byte offset of an array or vector field in its root, as a Field pointer
// to its elements holds it. A pointer to a field beyond 4 GiB into the root
// cannot be made.
#[cold]
#[inline(never)]
#[track_caller]
fn field_offset_too_large(offset: usize) -> ! {
    panic!("field offset {offset} is too large for a pointer to its elements")
}

#[inline]
#[track_caller]
fn field_offset(offset: usize) -> u32 {
    u32::try_from(offset).unwrap_or_else(|_| field_offset_too_large(offset))
}

// What a Field pointer points to: a field, at the byte offset of the
// pointer's offset in the root, or the element, at the index of the
// pointer's offset, of the array or vector field at the byte offset that
// the pointer holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldShape {
    Single,
    Array,
    Vec,
}

pub enum StrongPtr<T> {
    StackSingle(Rc<RefCell<T>>),
    Vec {
        rc: Rc<RefCell<Vec<T>>>,
        offset: usize,
    },
    StackArray {
        rc: Rc<RefCell<Box<[T]>>>,
        offset: usize,
    },
    Nested {
        root: SliceRoot,
        parent: Rc<dyn SliceParent<T>>,
        offset: usize,
    },
    Field {
        root: Rc<dyn Root>,
        offset: usize,
        field: u32,
        shape: FieldShape,
    },
    Reinterpreted {
        alloc: OriginalAlloc,
        byte_offset: usize,
        byte_size: usize,
        // Local buffer for deref(). None until first access.
        // Read-through: refreshed from alloc on every deref() call.
        cell: RefCell<Option<T>>,
    },
}

impl<T: ByteRepr> StrongPtr<T> {
    // Inlined together with Ptr::upgrade so that the match on the kind of
    // the pointer is folded away.
    #[inline(always)]
    pub fn deref(&self) -> Ref<'_, T> {
        match self {
            StrongPtr::StackSingle(rc) => rc.borrow(),
            StrongPtr::Vec { rc, offset } => Ref::map(rc.borrow(), |v| &v[*offset]),
            StrongPtr::StackArray { rc, offset } => Ref::map(rc.borrow(), |a| &a[*offset]),
            StrongPtr::Nested {
                root,
                parent,
                offset,
            } => Ref::map(parent.borrow_slice(root), |v| &v[*offset]),
            StrongPtr::Field {
                root,
                offset,
                field,
                shape,
            } => match shape {
                FieldShape::Single => Ptr::borrow_field(&**root, *offset),
                _ => Ptr::borrow_field_elem(&**root, *field, *shape, *offset),
            },
            StrongPtr::Reinterpreted {
                alloc,
                byte_offset,
                byte_size,
                cell,
            } => Self::deref_reinterpreted(alloc, *byte_offset, *byte_size, cell),
        }
    }

    #[inline(never)]
    fn deref_reinterpreted<'a>(
        alloc: &OriginalAlloc,
        byte_offset: usize,
        byte_size: usize,
        cell: &'a RefCell<Option<T>>,
    ) -> Ref<'a, T> {
        // Read-through: always re-read from the original allocation.
        with_scratch(byte_size, |buf| {
            alloc.read_bytes(byte_offset, buf);
            *cell.borrow_mut() = Some(T::from_bytes(buf));
        });
        Ref::map(cell.borrow(), |opt| opt.as_ref().unwrap())
    }
}

impl<T> Clone for PtrKind<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        match self {
            PtrKind::Null => PtrKind::Null,
            PtrKind::StackVec(weak) => PtrKind::StackVec(weak.clone()),
            PtrKind::HeapVec(weak) => PtrKind::HeapVec(weak.clone()),
            PtrKind::Nested(parent) => PtrKind::Nested(Rc::clone(parent)),
            PtrKind::StackSingle(weak) => PtrKind::StackSingle(weak.clone()),
            PtrKind::HeapSingle(weak) => PtrKind::HeapSingle(weak.clone()),
            PtrKind::StackArray(weak) => PtrKind::StackArray(weak.clone()),
            PtrKind::HeapArray(weak) => PtrKind::HeapArray(weak.clone()),
            PtrKind::Field(root, field, shape) => PtrKind::Field(root.clone(), *field, *shape),
            PtrKind::Reinterpreted(data) => PtrKind::Reinterpreted(Rc::clone(data)),
            PtrKind::Address(size) => PtrKind::Address(*size),
        }
    }
}

pub struct Ptr<T> {
    pub(crate) offset: usize,
    pub(crate) kind: PtrKind<T>,
}

impl<T> Default for Ptr<T> {
    fn default() -> Self {
        Self {
            offset: 0,
            kind: Default::default(),
        }
    }
}

impl<T> crate::ZeroInitialization for Ptr<T> {
    #[inline]
    fn zero_init() -> Self {
        Ptr::null()
    }
}

impl<T> Clone for Ptr<T> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            offset: self.offset,
            kind: self.kind.clone(),
        }
    }
}

impl<T: ByteRepr> PartialEq for Ptr<T> {
    fn eq(&self, other: &Self) -> bool {
        if self.same_form(other) {
            return self.offset == other.offset;
        }
        self.cmp_forms(other).is_eq()
    }
}

impl<T: ByteRepr> Eq for Ptr<T> {}

impl<T: ByteRepr> Ord for Ptr<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.same_form(other) {
            return self.offset.cmp(&other.offset);
        }
        self.cmp_forms(other)
    }
}

impl<T: ByteRepr> PartialOrd for Ptr<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ptr<T> {
    #[inline]
    pub fn null() -> Self {
        Self {
            offset: 0,
            kind: PtrKind::Null,
        }
    }

    #[inline]
    pub fn alloc(value: T) -> Self {
        let owner = Rc::new(RefCell::new(value));
        let weak = Rc::downgrade(&owner);
        let _ = Rc::into_raw(owner);
        Self {
            offset: 0,
            kind: PtrKind::HeapSingle(weak),
        }
    }

    #[inline]
    pub fn alloc_array(array: Box<[T]>) -> Self {
        let owner = Rc::new(RefCell::new(array));
        let weak = Rc::downgrade(&owner);
        let _ = Rc::into_raw(owner);
        Self {
            offset: 0,
            kind: PtrKind::HeapArray(weak),
        }
    }

    #[inline]
    pub fn delete(&self) {
        match &self.kind {
            PtrKind::HeapSingle(weak) => drop(reclaim(weak, "ub: invalid delete")),
            PtrKind::HeapArray(weak) => drop(reclaim(weak, "ub: invalid delete")),
            PtrKind::HeapVec(weak) => drop(reclaim(weak, "ub: invalid delete")),
            PtrKind::Reinterpreted(data) => data.alloc.delete(),
            PtrKind::Address(_) => escape::invalid(self.offset),
            PtrKind::Null => {}
            _ => panic!("ub: invalid delete"),
        }
    }

    #[inline]
    pub fn is_null(&self) -> bool {
        matches!(self.kind, PtrKind::Null)
    }

    // For Reinterpreted, Field and Address, Ptr::offset is in bytes. For all other
    // variants, Ptr::offset is in elements (step = 1). This helper converts
    // between user-facing element counts and the internal offset units.
    #[inline]
    fn elem_step(&self) -> usize {
        match &self.kind {
            PtrKind::Reinterpreted(data) => data.elem_byte_size,
            PtrKind::Field(_, _, FieldShape::Single) => std::mem::size_of::<T>().max(1),
            PtrKind::Address(size) => *size as usize,
            _ => 1,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        match &self.kind {
            PtrKind::Null => 0,
            PtrKind::StackSingle(_)
            | PtrKind::HeapSingle(_)
            | PtrKind::Field(_, _, FieldShape::Single) => 1,
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => upgrade(weak).borrow().len(),
            PtrKind::Nested(parent) => parent.borrow_slice(&parent.root()).len(),
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => upgrade(weak).borrow().len(),
            PtrKind::Field(root, field, _) => upgrade(root).len_at(*field as usize),
            PtrKind::Reinterpreted(data) => data.alloc.total_byte_len() / data.elem_byte_size,
            PtrKind::Address(_) => escape::invalid(self.offset),
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn offset(&self, offset: impl TryInto<isize>) -> Self {
        // Compute the offset before cloning kind, as it may panic. Otherwise,
        // the optimizer can't remove the clone. Same in to_last/to_end.
        Self {
            offset: self.offset_by(offset),
            kind: self.kind.clone(),
        }
    }

    #[inline]
    pub fn get_offset(&self) -> usize {
        self.offset / self.elem_step()
    }

    #[inline]
    pub fn to_last(&self) -> Self {
        // A field is a single object, whose offset is that of the pointer.
        if let PtrKind::Field(_, _, FieldShape::Single) = self.kind {
            return self.clone();
        }
        Self {
            offset: self.len().wrapping_sub(1).wrapping_mul(self.elem_step()),
            kind: self.kind.clone(),
        }
    }

    #[inline]
    pub fn to_end(&self) -> Self {
        if let PtrKind::Field(_, _, FieldShape::Single) = self.kind {
            return self.offset(1);
        }
        Self {
            offset: self.len().wrapping_mul(self.elem_step()),
            kind: self.kind.clone(),
        }
    }

    #[inline(always)]
    pub fn upgrade(&self) -> StrongPtr<T> {
        match &self.kind {
            PtrKind::Null => null_deref(),
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                check_single(self.offset);
                StrongPtr::StackSingle(upgrade(weak))
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => StrongPtr::Vec {
                rc: upgrade(weak),
                offset: self.offset,
            },
            PtrKind::Nested(parent) => StrongPtr::Nested {
                root: parent.root(),
                parent: Rc::clone(parent),
                offset: self.offset,
            },
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => StrongPtr::StackArray {
                rc: upgrade(weak),
                offset: self.offset,
            },
            PtrKind::Field(root, field, shape) => StrongPtr::Field {
                root: upgrade(root),
                offset: self.offset,
                field: *field,
                shape: *shape,
            },
            PtrKind::Reinterpreted(data) => StrongPtr::Reinterpreted {
                alloc: data.alloc.clone(),
                byte_offset: self.offset,
                byte_size: data.elem_byte_size,
                cell: RefCell::new(None),
            },
            PtrKind::Address(_) => escape::invalid(self.offset),
        }
    }

    // Whether the pointers point into the same container, or to fields of the
    // same Value, and have offsets in the same units, and so they are compared
    // by them, e.g., pointers that hold only addresses. Pointers for which
    // this is not known without looking at what they point to are compared by
    // their places, e.g., an element of an array of pointers and a view of its
    // bytes, or elements reached through different parents.
    #[inline(always)]
    fn same_form(&self, other: &Self) -> bool {
        match (&self.kind, &other.kind) {
            (PtrKind::Null, PtrKind::Null) | (PtrKind::Address(_), PtrKind::Address(_)) => true,
            (
                PtrKind::StackSingle(a) | PtrKind::HeapSingle(a),
                PtrKind::StackSingle(b) | PtrKind::HeapSingle(b),
            ) => a.ptr_eq(b),
            (
                PtrKind::StackArray(a) | PtrKind::HeapArray(a),
                PtrKind::StackArray(b) | PtrKind::HeapArray(b),
            ) => a.ptr_eq(b),
            (
                PtrKind::StackVec(a) | PtrKind::HeapVec(a),
                PtrKind::StackVec(b) | PtrKind::HeapVec(b),
            ) => a.ptr_eq(b),
            (PtrKind::Nested(a), PtrKind::Nested(b)) => Rc::ptr_eq(a, b),
            (PtrKind::Field(a, a_field, a_shape), PtrKind::Field(b, b_field, b_shape)) => {
                a_field == b_field && a_shape == b_shape && a.ptr_eq(b)
            }
            (PtrKind::Reinterpreted(a), PtrKind::Reinterpreted(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }

    // The order of pointers of different forms. The size of T, which not every
    // type has, is only needed for those into different parts of a Value.
    #[inline(never)]
    fn cmp_forms(&self, other: &Self) -> std::cmp::Ordering
    where
        T: ByteRepr,
    {
        let (a, b) = (self.container_place(), other.container_place());
        match (a, b) {
            _ if a == b => self.elem_index().cmp(&other.elem_index()),
            (Place::Value(x, _), Place::Value(y, _)) if x == y => self.place().cmp(&other.place()),
            _ => a.cmp(&b),
        }
    }

    #[inline(always)]
    pub fn write(&self, value: T)
    where
        T: ByteRepr,
    {
        self.with_mut(|v| *v = value);
    }

    pub fn reinterpret_cast<U: ByteRepr>(&self) -> Ptr<U>
    where
        T: ByteRepr,
    {
        if TypeId::of::<T>() == TypeId::of::<U>() {
            let self_any: &dyn Any = self;
            return self_any.downcast_ref::<Ptr<U>>().unwrap().clone();
        }

        if let PtrKind::Address(_) = self.kind {
            return Ptr::at_address(self.offset);
        }
        match self.original_alloc() {
            Some((alloc, byte_offset)) => Ptr::<U>::from_original_alloc(alloc, byte_offset),
            None => Ptr::null(),
        }
    }

    // The original allocation this pointer refers to, together with the byte
    // offset of the pointer into it. None for null pointers.
    pub(crate) fn original_alloc(&self) -> Option<(OriginalAlloc, usize)>
    where
        T: ByteRepr,
    {
        Some(match &self.kind {
            PtrKind::Null => return None,
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                (OriginalAlloc::single(weak), self.elem_bytes())
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => {
                (OriginalAlloc::slice(weak), self.elem_bytes())
            }
            PtrKind::Nested(parent) => (OriginalAlloc::nested(parent), self.elem_bytes()),
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => {
                (OriginalAlloc::slice(weak), self.elem_bytes())
            }
            PtrKind::Field(root, _, FieldShape::Single) => {
                (OriginalAlloc::field::<T>(root, self.offset), 0)
            }
            PtrKind::Field(..) => (
                OriginalAlloc::nested(&self.field_elem_parent()),
                self.elem_bytes(),
            ),
            PtrKind::Reinterpreted(data) => (data.alloc.clone(), self.offset),
            PtrKind::Address(_) => escape::invalid(self.offset),
        })
    }

    // The pointer to the array or vector field that a Field pointer to an
    // element points into, as the parent of a Nested pointer.
    pub(crate) fn field_elem_parent(&self) -> Rc<dyn SliceParent<T>>
    where
        T: ByteRepr,
    {
        let PtrKind::Field(root, field, shape) = &self.kind else {
            unreachable!()
        };
        let offset = *field as usize;
        let root = root.clone();
        match shape {
            FieldShape::Array => Rc::new(Ptr::<Box<[T]>> {
                offset,
                kind: PtrKind::Field(root, 0, FieldShape::Single),
            }),
            FieldShape::Vec => Rc::new(Ptr::<Vec<T>> {
                offset,
                kind: PtrKind::Field(root, 0, FieldShape::Single),
            }),
            FieldShape::Single => unreachable!(),
        }
    }

    // A pointer that views the bytes of `alloc`, starting at `byte_offset`, as
    // a sequence of `T`. This is the only allocation of a reinterpret cast.
    pub(crate) fn from_original_alloc(alloc: OriginalAlloc, byte_offset: usize) -> Self
    where
        T: ByteRepr,
    {
        if T::byte_size() == 0 {
            panic!("cannot reinterpret_cast to zero-sized type");
        }
        // Storage of Ts is accessed through a pointer to its elements, rather
        // than through a view of its bytes.
        if byte_offset.is_multiple_of(T::byte_size())
            && let Some(ptr) = Self::native(&alloc, byte_offset / T::byte_size())
        {
            return ptr;
        }
        Self::view(alloc, byte_offset, T::byte_size())
    }

    fn view(alloc: OriginalAlloc, byte_offset: usize, elem_byte_size: usize) -> Self {
        Ptr {
            offset: byte_offset,
            kind: PtrKind::Reinterpreted(Rc::new(ReinterpretedView {
                alloc,
                elem_byte_size,
            })),
        }
    }
}

impl<T> Ptr<T> {
    #[inline(always)]
    pub fn with_mut<R>(&self, f: impl FnOnce(&mut T) -> R) -> R
    where
        T: ByteRepr,
    {
        self.with_mut_at_raw(self.offset, f)
    }

    // Like `self.offset(idx).with_mut(f)`, without the intermediate pointer.
    #[inline(always)]
    pub fn with_mut_at<R>(&self, idx: impl TryInto<isize>, f: impl FnOnce(&mut T) -> R) -> R
    where
        T: ByteRepr,
    {
        self.with_mut_at_raw(self.offset_by(idx), f)
    }

    #[inline(always)]
    pub fn write_at(&self, idx: impl TryInto<isize>, value: T)
    where
        T: ByteRepr,
    {
        self.with_mut_at(idx, |v| *v = value);
    }

    // The internal offset of `self.offset(idx)`.
    #[inline(always)]
    fn offset_by(&self, idx: impl TryInto<isize>) -> usize {
        let idx = idx.try_into().ok().expect("the offset must fit in a isize");
        self.offset
            .wrapping_add(idx.wrapping_mul(self.elem_step() as isize) as usize)
    }

    #[inline(always)]
    fn with_mut_at_raw<R>(&self, offset: usize, f: impl FnOnce(&mut T) -> R) -> R
    where
        T: ByteRepr,
    {
        match &self.kind {
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                check_single(offset);
                let rc = upgrade(weak);
                let mut borrow = rc.borrow_mut();
                f(&mut *borrow)
            }
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => {
                let rc = upgrade(weak);
                let mut borrow = rc.borrow_mut();
                f(&mut borrow[offset])
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => {
                let rc = upgrade(weak);
                let mut borrow = rc.borrow_mut();
                f(&mut borrow[offset])
            }
            PtrKind::Nested(parent) => {
                let mut f = Some(f);
                let mut result = None;
                parent.with_elem_mut(offset, &mut |v| result = Some(f.take().unwrap()(v)));
                result.unwrap()
            }
            PtrKind::Field(root, _, FieldShape::Single) => {
                let root = upgrade(root);
                f(&mut Self::borrow_field_mut(&*root, offset))
            }
            PtrKind::Field(root, field, shape) => {
                let root = upgrade(root);
                f(&mut Self::borrow_field_elem_mut(
                    &*root, *field, *shape, offset,
                ))
            }
            PtrKind::Reinterpreted(data) => Self::with_mut_reinterpreted(data, offset, f),
            PtrKind::Address(_) => escape::invalid(self.offset),
            PtrKind::Null => null_deref(),
        }
    }

    // Borrows element `idx` of the array or vector field at byte `field` of
    // `root`, which a Field pointer to an element points to. It is not inlined
    // into every access, unlike the borrows of the other kinds of pointers.
    #[inline(never)]
    pub(crate) fn borrow_field_elem(
        root: &dyn Root,
        field: u32,
        shape: FieldShape,
        idx: usize,
    ) -> Ref<'_, T>
    where
        T: 'static,
    {
        let field = field as usize;
        match shape {
            FieldShape::Array => Ref::map(Ptr::<Box<[T]>>::borrow_field(root, field), |a| &a[idx]),
            FieldShape::Vec => Ref::map(Ptr::<Vec<T>>::borrow_field(root, field), |v| &v[idx]),
            FieldShape::Single => unreachable!(),
        }
    }

    #[inline(never)]
    pub(crate) fn borrow_field_elem_mut(
        root: &dyn Root,
        field: u32,
        shape: FieldShape,
        idx: usize,
    ) -> RefMut<'_, T>
    where
        T: 'static,
    {
        let field = field as usize;
        match shape {
            FieldShape::Array => RefMut::map(Ptr::<Box<[T]>>::borrow_field_mut(root, field), |a| {
                &mut a[idx]
            }),
            FieldShape::Vec => RefMut::map(Ptr::<Vec<T>>::borrow_field_mut(root, field), |v| {
                &mut v[idx]
            }),
            FieldShape::Single => unreachable!(),
        }
    }

    #[inline(never)]
    fn with_mut_reinterpreted<R>(
        data: &ReinterpretedView,
        offset: usize,
        f: impl FnOnce(&mut T) -> R,
    ) -> R
    where
        T: ByteRepr,
    {
        with_scratch(data.elem_byte_size, |buf| {
            data.alloc.read_bytes(offset, buf);
            let mut val = T::from_bytes(buf);
            let ret = f(&mut val);
            val.to_bytes(buf);
            data.alloc.write_bytes(offset, buf);
            ret
        })
    }

    #[inline(always)]
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R
    where
        T: ByteRepr,
    {
        self.with_at_raw(self.offset, f)
    }

    // Like `self.offset(idx).with(f)`, without the intermediate pointer.
    #[inline(always)]
    pub fn with_at<R>(&self, idx: impl TryInto<isize>, f: impl FnOnce(&T) -> R) -> R
    where
        T: ByteRepr,
    {
        self.with_at_raw(self.offset_by(idx), f)
    }

    #[inline(always)]
    fn with_at_raw<R>(&self, offset: usize, f: impl FnOnce(&T) -> R) -> R
    where
        T: ByteRepr,
    {
        match &self.kind {
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                check_single(offset);
                let rc = upgrade(weak);
                let borrow = rc.borrow();
                f(&*borrow)
            }
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => {
                let rc = upgrade(weak);
                let borrow = rc.borrow();
                f(&borrow[offset])
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => {
                let rc = upgrade(weak);
                let borrow = rc.borrow();
                f(&borrow[offset])
            }
            PtrKind::Nested(parent) => {
                let mut f = Some(f);
                let mut result = None;
                parent.with_elem(offset, &mut |v| result = Some(f.take().unwrap()(v)));
                result.unwrap()
            }
            PtrKind::Field(root, _, FieldShape::Single) => {
                let root = upgrade(root);
                f(&Self::borrow_field(&*root, offset))
            }
            PtrKind::Field(root, field, shape) => {
                let root = upgrade(root);
                f(&Self::borrow_field_elem(&*root, *field, *shape, offset))
            }
            PtrKind::Reinterpreted(data) => Self::with_reinterpreted(data, offset, f),
            PtrKind::Address(_) => escape::invalid(self.offset),
            PtrKind::Null => null_deref(),
        }
    }

    #[inline(never)]
    fn with_reinterpreted<R>(data: &ReinterpretedView, offset: usize, f: impl FnOnce(&T) -> R) -> R
    where
        T: ByteRepr,
    {
        with_scratch(data.elem_byte_size, |buf| {
            data.alloc.read_bytes(offset, buf);
            f(&T::from_bytes(buf))
        })
    }
}

// Takes back the reference to a heap allocation that Ptr::alloc leaked, which
// must be its only one, to free the allocation or to own it.
#[track_caller]
pub(crate) fn reclaim<A: ?Sized>(weak: &Weak<A>, msg: &str) -> Rc<A> {
    assert_eq!(Weak::strong_count(weak), 1, "{msg}");
    let strong = weak.upgrade().unwrap();
    // SAFETY: the reference that Ptr::alloc leaked is the one counted above.
    drop(unsafe { Rc::from_raw(Rc::as_ptr(&strong)) });
    strong
}

#[cold]
#[inline(never)]
#[track_caller]
pub(crate) fn null_deref() -> ! {
    panic!("ub: null pointer")
}

#[cold]
#[inline(never)]
#[track_caller]
pub(crate) fn dangling() -> ! {
    panic!("ub: dangling pointer")
}

// The object that weak points to, which must not have been freed.
#[inline]
pub(crate) fn upgrade<A: ?Sized>(weak: &Weak<A>) -> Rc<A> {
    weak.upgrade().unwrap_or_else(|| dangling())
}

// A pointer to a single object can only be dereferenced at offset 0, not
// past the object.
#[inline(always)]
#[track_caller]
fn check_single(offset: usize) {
    #[cold]
    #[inline(never)]
    #[track_caller]
    fn out_of_bounds(offset: usize) -> ! {
        panic!("ub: access at offset {offset} of a single object")
    }
    if offset != 0 {
        out_of_bounds(offset)
    }
}

impl<T: CChar> Ptr<T> {
    pub fn with_slice_mut<R>(&self, len: usize, f: impl FnOnce(&mut [T]) -> R) -> R {
        let off = self.offset;
        match &self.kind {
            PtrKind::Null if len == 0 => f(&mut []),
            PtrKind::Null => null_deref(),
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                assert!(off == 0 && len <= 1, "ub: with_slice_mut out of bounds");
                let rc = upgrade(weak);
                let mut b = rc.borrow_mut();
                f(&mut std::slice::from_mut(&mut *b)[..len])
            }
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => {
                let rc = upgrade(weak);
                let mut b = rc.borrow_mut();
                f(&mut b[off..off + len])
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => {
                let rc = upgrade(weak);
                let mut b = rc.borrow_mut();
                f(&mut b[off..off + len])
            }
            PtrKind::Nested(parent) => {
                let root = parent.root();
                f(&mut parent.borrow_slice_mut(&root)[off..off + len])
            }
            PtrKind::Field(root, field, shape) => {
                let root = upgrade(root);
                let field = *field as usize;
                match shape {
                    FieldShape::Single => {
                        assert!(len <= 1, "ub: with_slice_mut out of bounds");
                        let mut b = Self::borrow_field_mut(&*root, off);
                        f(&mut std::slice::from_mut(&mut *b)[..len])
                    }
                    FieldShape::Array => {
                        f(&mut Ptr::<Box<[T]>>::borrow_field_mut(&*root, field)[off..off + len])
                    }
                    FieldShape::Vec => {
                        f(&mut Ptr::<Vec<T>>::borrow_field_mut(&*root, field)[off..off + len])
                    }
                }
            }
            PtrKind::Reinterpreted(data) => with_scratch(len, |buf| {
                data.alloc.read_bytes(off, buf);
                let r = T::with_bytes_mut(buf, f);
                data.alloc.write_bytes(off, buf);
                r
            }),
            PtrKind::Address(_) => escape::invalid(off),
        }
    }

    pub fn with_slice<R>(&self, len: usize, f: impl FnOnce(&[T]) -> R) -> R {
        let off = self.offset;
        match &self.kind {
            PtrKind::Null if len == 0 => f(&[]),
            PtrKind::Null => null_deref(),
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                assert!(off == 0 && len <= 1, "ub: with_slice out of bounds");
                let rc = upgrade(weak);
                let b = rc.borrow();
                f(&std::slice::from_ref(&*b)[..len])
            }
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => {
                let rc = upgrade(weak);
                let b = rc.borrow();
                f(&b[off..off + len])
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => {
                let rc = upgrade(weak);
                let b = rc.borrow();
                f(&b[off..off + len])
            }
            PtrKind::Nested(parent) => {
                let root = parent.root();
                f(&parent.borrow_slice(&root)[off..off + len])
            }
            PtrKind::Field(root, field, shape) => {
                let root = upgrade(root);
                let field = *field as usize;
                match shape {
                    FieldShape::Single => {
                        assert!(len <= 1, "ub: with_slice out of bounds");
                        let b = Self::borrow_field(&*root, off);
                        f(&std::slice::from_ref(&*b)[..len])
                    }
                    FieldShape::Array => {
                        f(&Ptr::<Box<[T]>>::borrow_field(&*root, field)[off..off + len])
                    }
                    FieldShape::Vec => {
                        f(&Ptr::<Vec<T>>::borrow_field(&*root, field)[off..off + len])
                    }
                }
            }
            PtrKind::Reinterpreted(data) => with_scratch(len, |buf| {
                data.alloc.read_bytes(off, buf);
                T::with_bytes_mut(buf, |s| f(s))
            }),
            PtrKind::Address(_) => escape::invalid(off),
        }
    }
}

impl<T: crate::TriviallyCopyable + ByteRepr> Ptr<T> {
    #[inline(always)]
    pub fn read(&self) -> T {
        self.with(T::trivial_copy)
    }

    // Like `self.offset(idx).read()`, without the intermediate pointer.
    #[inline(always)]
    pub fn read_at(&self, idx: impl TryInto<isize>) -> T {
        self.with_at(idx, T::trivial_copy)
    }
}

impl<T: ByteRepr> Ptr<T> {
    // Swaps the values that the pointers point to, as std::swap, which moves
    // them instead of copying them, so no copy constructors are run. The
    // values of reinterpret casts only exist as bytes, so their bytes are
    // swapped. Two values in the same allocation can't be borrowed at once,
    // and so, unless they are elements of the same array, they are swapped
    // through a temporary that `take` moves the value of self into.
    pub fn swap_with(&self, other: &Self, take: impl FnOnce(&Self) -> T) {
        if matches!(self.kind, PtrKind::Reinterpreted(_))
            || matches!(other.kind, PtrKind::Reinterpreted(_))
        {
            self.swap_bytes(other);
        } else if self == other {
        } else if root_address(&self.slice_root()) == root_address(&other.slice_root()) {
            self.swap_in_root(other, take);
        } else {
            self.with_mut(|a| other.with_mut(|b| std::mem::swap(a, b)));
        }
    }

    fn swap_bytes(&self, other: &Self) {
        let (a, a_offset) = self.original_alloc().unwrap_or_else(|| null_deref());
        let (b, b_offset) = other.original_alloc().unwrap_or_else(|| null_deref());
        let len = T::byte_size();
        with_scratch(2 * len, |buf: &mut [u8]| {
            let (x, y) = buf.split_at_mut(len);
            a.read_bytes(a_offset, x);
            b.read_bytes(b_offset, y);
            a.write_bytes(a_offset, y);
            b.write_bytes(b_offset, x);
        });
    }

    #[inline(never)]
    fn swap_in_root(&self, other: &Self, take: impl FnOnce(&Self) -> T) {
        match (&self.kind, &other.kind) {
            (
                PtrKind::StackArray(a) | PtrKind::HeapArray(a),
                PtrKind::StackArray(_) | PtrKind::HeapArray(_),
            ) => {
                let rc = upgrade(a);
                rc.borrow_mut().swap(self.offset, other.offset);
            }
            (
                PtrKind::StackVec(a) | PtrKind::HeapVec(a),
                PtrKind::StackVec(_) | PtrKind::HeapVec(_),
            ) => {
                let rc = upgrade(a);
                rc.borrow_mut().swap(self.offset, other.offset);
            }
            _ => match (self.elem_parent(), other.elem_parent()) {
                (Some(a), Some(_)) if self.container_place() == other.container_place() => {
                    let root = a.root();
                    a.borrow_slice_mut(&root).swap(self.offset, other.offset);
                }
                _ => {
                    let mut tmp = take(self);
                    other.with_mut(|b| std::mem::swap(b, &mut tmp));
                    self.with_mut(|a| std::mem::swap(a, &mut tmp));
                }
            },
        }
    }

    // The array or vector that the pointer points into, if it points to an
    // element of a nested container or of an array or vector field.
    fn elem_parent(&self) -> Option<Rc<dyn SliceParent<T>>> {
        match &self.kind {
            PtrKind::Nested(parent) => Some(parent.clone()),
            PtrKind::Field(_, _, FieldShape::Array | FieldShape::Vec) => {
                Some(self.field_elem_parent())
            }
            _ => None,
        }
    }
}

// The address of the RefCell that holds an allocation.
fn root_address(root: &SliceRoot) -> *const () {
    match root {
        SliceRoot::Alloc(rc) => Rc::as_ptr(rc) as *const (),
        SliceRoot::Field(rc) => Rc::as_ptr(rc) as *const (),
    }
}

// Moves the element at(order[i]) to at(i), for every i, as std::sort does
// once it knows the order. The elements are swapped, which moves them instead
// of copying them.
pub fn reorder<T: ByteRepr>(mut order: Vec<isize>, at: impl Fn(isize) -> Ptr<T>) {
    for i in 0..order.len() {
        let mut cur = i;
        while order[cur] as usize != i {
            let next = order[cur] as usize;
            at(cur as isize).swap_with(&at(next as isize), |_| {
                unreachable!("the elements of a range are in the same array")
            });
            order[cur] = cur as isize;
            cur = next;
        }
        order[cur] = cur as isize;
    }
}

impl<T: std::io::Write + ByteRepr> Ptr<T> {
    pub fn write_fmt(&self, args: std::fmt::Arguments<'_>) -> std::io::Result<()> {
        self.with_mut(|inner| inner.write_fmt(args))
    }

    pub fn write_all(&self, buf: &[u8]) -> std::io::Result<()> {
        self.with_mut(|inner| inner.write_all(buf))
    }
}

impl<T: ByteRepr> Sub for Ptr<T> {
    type Output = isize;
    fn sub(self, other: Self) -> Self::Output {
        if self.same_form(&other) {
            return (self.get_offset() as isize).wrapping_sub(other.get_offset() as isize);
        }
        // Pointers into different arrays, e.g., the rows of a 2D array, are not
        // subtracted, unless one is a view of bytes, which may be in either.
        let view = |p: &Self| matches!(p.kind, PtrKind::Reinterpreted(_));
        let (Place::Value(a, x), Place::Value(b, y)) = (self.place(), other.place()) else {
            panic!("ub: invalid subtraction")
        };
        assert!(
            view(&self) || view(&other) || self.container_place() == other.container_place(),
            "ub: invalid subtraction"
        );
        assert_eq!(a, b, "ub: invalid subtraction");
        (x.wrapping_sub(y) as isize) / T::byte_size() as isize
    }
}

macro_rules! impl_ptr_add_sub_assign {
    ($($rhs:ty),+) => { $(
        impl<T> std::ops::AddAssign<$rhs> for Ptr<T> {
            #[inline]
            fn add_assign(&mut self, other: $rhs) {
                let step = self.elem_step();
                self.offset = self.offset.wrapping_add(
                    ((other as isize).wrapping_mul(step as isize)) as usize,
                );
            }
        }
        impl<T> std::ops::SubAssign<$rhs> for Ptr<T> {
            #[inline]
            fn sub_assign(&mut self, other: $rhs) {
                let step = self.elem_step();
                self.offset = self.offset.wrapping_sub(
                    ((other as isize).wrapping_mul(step as isize)) as usize,
                );
            }
        }
    )+ }
}
impl_ptr_add_sub_assign!(i32, u32, i64, u64, isize, usize);

macro_rules! impl_ptr_add_sub {
    ($($rhs:ty),+) => { $(
        impl<T> std::ops::Add<$rhs> for &Ptr<T> {
            type Output = Ptr<T>;
            #[inline]
            fn add(self, other: $rhs) -> Ptr<T> { let mut r = self.clone(); r += other; r }
        }
        impl<T> std::ops::Sub<$rhs> for &Ptr<T> {
            type Output = Ptr<T>;
            #[inline]
            fn sub(self, other: $rhs) -> Ptr<T> { let mut r = self.clone(); r += -(other as isize); r }
        }
        impl<T> std::ops::Add<$rhs> for Ptr<T> {
            type Output = Self;
            #[inline]
            fn add(mut self, other: $rhs) -> Self { self += other; self }
        }
        impl<T> std::ops::Sub<$rhs> for Ptr<T> {
            type Output = Self;
            #[inline]
            fn sub(mut self, other: $rhs) -> Self { self += -(other as isize); self }
        }
    )+ }
}
impl_ptr_add_sub!(i32, u32, i64, u64, isize, usize);

impl<T> PostfixInc for Ptr<T> {
    #[inline]
    fn postfix_inc(&mut self) -> Self {
        let ret = self.clone();
        self.offset = self.offset.wrapping_add(self.elem_step());
        ret
    }
}

impl<T> PostfixDec for Ptr<T> {
    #[inline]
    fn postfix_dec(&mut self) -> Self {
        let ret = self.clone();
        self.offset = self.offset.wrapping_sub(self.elem_step());
        ret
    }
}

impl<T> PrefixInc for Ptr<T> {
    #[inline]
    fn prefix_inc(&mut self) -> &mut Self {
        self.offset = self.offset.wrapping_add(self.elem_step());
        self
    }
}

impl<T> PrefixDec for Ptr<T> {
    #[inline]
    fn prefix_dec(&mut self) -> &mut Self {
        self.offset = self.offset.wrapping_sub(self.elem_step());
        self
    }
}

pub trait AsPointer<T> {
    fn as_pointer(&self) -> Ptr<T>;
}

// A pointer to the elements of the container that self holds, which is what
// the container decays to, e.g., `v.decay()` for `v.as_pointer().decay()`.
pub trait DecayPointer {
    type Pointer;

    fn decay(&self) -> Self::Pointer;
}

impl<T: ByteRepr> DecayPointer for Rc<RefCell<Vec<T>>> {
    type Pointer = Ptr<T>;

    #[inline]
    fn decay(&self) -> Ptr<T> {
        self.as_pointer().decay()
    }
}

impl<T> DecayPointer for Rc<RefCell<Box<[T]>>> {
    type Pointer = DecayT<Box<[T]>>;

    #[inline]
    fn decay(&self) -> Self::Pointer {
        Ptr {
            offset: 0,
            kind: PtrKind::StackArray(Rc::downgrade(self)),
        }
    }
}

impl<T> DecayPointer for Option<Rc<RefCell<Box<[T]>>>> {
    type Pointer = DecayT<Box<[T]>>;

    #[inline]
    fn decay(&self) -> Self::Pointer {
        match self {
            None => Ptr::null(),
            Some(p) => p.decay(),
        }
    }
}

impl<T> AsPointer<T> for Rc<RefCell<T>> {
    #[inline]
    fn as_pointer(&self) -> Ptr<T> {
        Ptr {
            offset: 0,
            kind: PtrKind::StackSingle(Rc::downgrade(self)),
        }
    }
}

impl<T> AsPointer<T> for Option<Rc<RefCell<T>>> {
    #[inline]
    fn as_pointer(&self) -> Ptr<T> {
        match self {
            None => Ptr::null(),
            Some(p) => p.as_pointer(),
        }
    }
}

impl<T: ByteRepr> Ptr<Vec<T>> {
    #[inline]
    pub fn decay(&self) -> Ptr<T> {
        match &self.kind {
            PtrKind::Null => Ptr::null(),
            PtrKind::StackSingle(weak) => Ptr {
                offset: self.offset,
                kind: PtrKind::StackVec(weak.clone()),
            },
            PtrKind::HeapSingle(weak) => Ptr {
                offset: self.offset,
                kind: PtrKind::HeapVec(weak.clone()),
            },
            // The elements of a field are reached through the struct.
            PtrKind::Field(root, _, FieldShape::Single) => Ptr {
                offset: 0,
                kind: PtrKind::Field(root.clone(), field_offset(self.offset), FieldShape::Vec),
            },
            PtrKind::StackVec(_)
            | PtrKind::HeapVec(_)
            | PtrKind::StackArray(_)
            | PtrKind::HeapArray(_)
            | PtrKind::Field(..)
            | PtrKind::Nested(_) => Ptr {
                offset: 0,
                kind: PtrKind::Nested(Rc::new(self.clone())),
            },
            PtrKind::Address(_) => Ptr::at_address(self.offset),
            _ => panic!("ub: invalid decay"),
        }
    }
}

impl<T: ByteRepr> Ptr<Box<[T]>> {
    #[inline]
    pub fn decay(&self) -> Ptr<T> {
        match &self.kind {
            PtrKind::Null => Ptr::null(),
            PtrKind::StackSingle(weak) => Ptr {
                offset: self.offset,
                kind: PtrKind::StackArray(weak.clone()),
            },
            PtrKind::HeapSingle(weak) => Ptr {
                offset: self.offset,
                kind: PtrKind::HeapArray(weak.clone()),
            },
            // The elements of a field are reached through the struct.
            PtrKind::Field(root, _, FieldShape::Single) => Ptr {
                offset: 0,
                kind: PtrKind::Field(root.clone(), field_offset(self.offset), FieldShape::Array),
            },
            PtrKind::StackVec(_)
            | PtrKind::HeapVec(_)
            | PtrKind::StackArray(_)
            | PtrKind::HeapArray(_)
            | PtrKind::Field(..)
            | PtrKind::Nested(_) => Ptr {
                offset: 0,
                kind: PtrKind::Nested(Rc::new(self.clone())),
            },
            PtrKind::Reinterpreted(data) => {
                Ptr::from_original_alloc(data.alloc.clone(), self.offset)
            }
            PtrKind::Address(_) => Ptr::at_address(self.offset),
        }
    }
}

impl<T: ByteRepr> Ptr<T> {
    // The pointer to the array of `len` elements whose first one the pointer
    // points to, as &r is for a reference r to an array. The inverse of
    // decay(), or a view of the elements as an array if they are only a part
    // of one, or of other types.
    pub fn to_array(&self, len: usize) -> Ptr<Box<[T]>> {
        let ptr = |offset, kind| Some(Ptr { offset, kind });
        let array = match &self.kind {
            PtrKind::Null => return Ptr::null(),
            _ if self.offset != 0 => None,
            PtrKind::StackArray(weak) => ptr(0, PtrKind::StackSingle(weak.clone())),
            PtrKind::HeapArray(weak) => ptr(0, PtrKind::HeapSingle(weak.clone())),
            PtrKind::Field(root, field, FieldShape::Array) => ptr(
                *field as usize,
                PtrKind::Field(root.clone(), 0, FieldShape::Single),
            ),
            PtrKind::Nested(parent) => parent.array(),
            _ => None,
        };
        if let Some(array) = array
            && array.with(|elems| elems.len()) == len
        {
            return array;
        }
        let (alloc, byte_offset) = self.original_alloc().unwrap();
        Ptr::view(alloc, byte_offset, len * T::byte_size())
    }
}

pub trait ToOwnedOption<T, O> {
    fn to_owned_opt(&self) -> Option<Rc<RefCell<O>>>;
}

impl<T> ToOwnedOption<T, T> for Ptr<T> {
    #[inline]
    fn to_owned_opt(&self) -> Option<Rc<RefCell<T>>> {
        match self.kind {
            PtrKind::Null => None,
            PtrKind::HeapSingle(ref weak) => {
                assert_eq!(self.offset, 0, "ub: invalid offset");
                Some(reclaim(weak, "ub: invalid pointer"))
            }
            PtrKind::StackSingle(_) | PtrKind::StackArray(_) => {
                panic!("Can't own a stack variable")
            }
            PtrKind::StackVec(_) | PtrKind::HeapVec(_) | PtrKind::Nested(_) => {
                panic!("Can't own a vector")
            }
            PtrKind::Field(..) => panic!("Can't own a field"),
            PtrKind::HeapArray(_) => panic!("Can't own an array variable as single"),
            PtrKind::Reinterpreted(_) => panic!("Can't own a reinterpreted pointer"),
            PtrKind::Address(_) => escape::invalid(self.offset),
        }
    }
}

impl<T> ToOwnedOption<T, Box<[T]>> for Ptr<T> {
    #[inline]
    fn to_owned_opt(&self) -> Option<Rc<RefCell<Box<[T]>>>> {
        match self.kind {
            PtrKind::Null => None,
            PtrKind::HeapArray(ref weak) => {
                assert_eq!(self.offset, 0, "ub: invalid offset");
                Some(reclaim(weak, "ub: invalid pointer"))
            }
            PtrKind::StackSingle(_) | PtrKind::StackArray(_) => {
                panic!("Can't own a stack variable")
            }
            PtrKind::StackVec(_) | PtrKind::HeapVec(_) | PtrKind::Nested(_) => {
                panic!("Can't own a vector")
            }
            PtrKind::Field(..) => panic!("Can't own a field"),
            PtrKind::HeapSingle(_) => panic!("Can't own a single variable as an array"),
            PtrKind::Reinterpreted(_) => panic!("Can't own a reinterpreted pointer"),
            PtrKind::Address(_) => escape::invalid(self.offset),
        }
    }
}

impl<T: ByteRepr> fmt::Debug for Ptr<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let address = match self.place() {
            Place::Null => 0,
            Place::Address(address) => address,
            Place::Value(value, offset) => value.wrapping_add(offset),
        };
        write!(f, "0x{address:x}")
    }
}

// The bytes of a pointer are those of its integer.
impl<T: ByteRepr> ByteRepr for Ptr<T> {
    #[inline]
    fn byte_size() -> usize {
        std::mem::size_of::<usize>()
    }
    fn to_bytes(&self, buf: &mut [u8]) {
        self.to_int().to_bytes(buf)
    }
    fn from_bytes(buf: &[u8]) -> Self {
        Self::from_int(usize::from_bytes(buf))
    }
}

// The bytes of the first `n` elements of a container, which `sum` adds up if
// their sizes differ, as those of rows do.
fn bytes_before<T: ByteRepr>(n: usize, sum: impl FnOnce() -> usize) -> usize {
    if n == 0 {
        0
    } else if T::VARIABLE_SIZE {
        sum()
    } else {
        n.wrapping_mul(T::byte_size())
    }
}

fn sum_bytes<T: ByteRepr>(elems: &[T], n: usize) -> usize {
    elems.iter().take(n).map(T::value_byte_size).sum()
}

// Casts between pointers and integers (see escape.rs).
impl<T: ByteRepr> Ptr<T> {
    // The integer of the pointer, as a cast to uintptr_t gives. Gives
    // addresses to the Value that it points into, if it has none.
    pub fn to_int(&self) -> usize {
        match &self.kind {
            PtrKind::Null => 0,
            PtrKind::Address(_) => self.offset,
            _ => {
                let (alloc, offset) = self.position();
                let (value, offset) = alloc.in_value(offset);
                escape::address_of(value, offset)
            }
        }
    }

    // The place of the pointer in the order of pointers.
    pub(crate) fn place(&self) -> Place {
        let place = self.container_place();
        match self.elem_index() {
            0 => place,
            _ => place.offset(self.elem_bytes()),
        }
    }

    // The index of the element that the pointer points to in the array or
    // vector that container_place() gives the place of.
    fn elem_index(&self) -> usize {
        match &self.kind {
            PtrKind::Null
            | PtrKind::Address(_)
            | PtrKind::Reinterpreted(_)
            | PtrKind::Field(_, _, FieldShape::Single) => 0,
            _ => self.offset,
        }
    }

    // The place of the first element of the array or vector that the pointer
    // points into, or that of the pointer if it points into none.
    fn container_place(&self) -> Place {
        match &self.kind {
            PtrKind::Null => Place::Null,
            PtrKind::Address(_) => Place::Address(self.offset),
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => Place::in_value(weak, 0),
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => Place::in_value(weak, 0),
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => Place::in_value(weak, 0),
            PtrKind::Field(root, _, FieldShape::Single) => Place::in_value(root, self.offset),
            PtrKind::Field(root, field, FieldShape::Array) => {
                Place::in_value(root, *field as usize)
            }
            PtrKind::Field(root, field, FieldShape::Vec) => {
                let root = upgrade(root);
                ElemStorage::own(&*Ptr::<Vec<T>>::borrow_field(&*root, *field as usize))
                    .buffer_place()
            }
            PtrKind::Nested(parent) => parent.place(),
            PtrKind::Reinterpreted(data) => data.alloc.place(self.offset),
        }
    }

    // The storage that the pointer points into, and its byte offset in it,
    // where it is in C. Unlike in original_alloc, an element of an array
    // field is in the storage of the struct, which keeps the parents of
    // pointers into arrays from being nested in arrays without end.
    pub(crate) fn position(&self) -> (OriginalAlloc, usize) {
        match &self.kind {
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                (OriginalAlloc::single(weak), self.elem_bytes())
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => {
                (OriginalAlloc::slice(weak), self.elem_bytes())
            }
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => {
                (OriginalAlloc::slice(weak), self.elem_bytes())
            }
            PtrKind::Field(root, _, FieldShape::Single) => {
                (OriginalAlloc::field::<T>(root, self.offset), 0)
            }
            // The elements of an array field are in the memory of the struct.
            PtrKind::Field(root, field, FieldShape::Array) => {
                let offset = (*field as usize).wrapping_add(self.elem_bytes());
                (OriginalAlloc::field::<T>(root, offset), 0)
            }
            // The elements of a vector field are in a buffer of their own.
            PtrKind::Field(_, _, FieldShape::Vec) => (
                OriginalAlloc::nested(&self.field_elem_parent()),
                self.elem_bytes(),
            ),
            PtrKind::Nested(parent) => {
                let offset = self.elem_bytes();
                match parent.elem_storage() {
                    ElemStorage::In(alloc, start) => (alloc, start.wrapping_add(offset)),
                    ElemStorage::Own(..) => (OriginalAlloc::nested(parent), offset),
                }
            }
            PtrKind::Reinterpreted(data) => (data.alloc.clone(), self.offset),
            PtrKind::Null | PtrKind::Address(_) => unreachable!(),
        }
    }

    // The bytes of the elements before the pointer in the container that it
    // points into.
    fn elem_bytes(&self) -> usize {
        let idx = self.offset;
        bytes_before::<T>(idx, || match &self.kind {
            PtrKind::StackSingle(weak) | PtrKind::HeapSingle(weak) => {
                sum_bytes(std::slice::from_ref(&*upgrade(weak).borrow()), idx)
            }
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => {
                sum_bytes(&upgrade(weak).borrow(), idx)
            }
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => {
                sum_bytes(&upgrade(weak).borrow(), idx)
            }
            PtrKind::Field(root, field, FieldShape::Array) => {
                let root = upgrade(root);
                sum_bytes(&Ptr::<Box<[T]>>::borrow_field(&*root, *field as usize), idx)
            }
            PtrKind::Field(root, field, FieldShape::Vec) => {
                let root = upgrade(root);
                sum_bytes(&Ptr::<Vec<T>>::borrow_field(&*root, *field as usize), idx)
            }
            PtrKind::Nested(parent) => sum_bytes(&parent.borrow_slice(&parent.root()), idx),
            _ => unreachable!(),
        })
    }

    // The pointer that a cast of an integer to it gives, as a cast from
    // uintptr_t does: to the object at the address, or one that holds only
    // the address if it is in no live object. The address one past the end of
    // an object is not in the next one, and so it is in that object.
    pub fn from_int(address: usize) -> Self {
        if address == 0 {
            return Self::null();
        }
        match escape::find(address) {
            escape::Found::Live(alloc, offset) => Self::from_original_alloc(alloc, offset),
            _ => Self::at_address(address),
        }
    }

    fn at_address(address: usize) -> Self {
        let size = u32::try_from(T::byte_size()).expect("the pointee is too large");
        Self {
            offset: address,
            kind: PtrKind::Address(size),
        }
    }

    // The pointer to element `idx` of the storage, if it holds Ts: an array or
    // vector Value, a single Value, or a vector that is not a Value.
    fn native(alloc: &OriginalAlloc, idx: usize) -> Option<Self> {
        if let Some(parent) = alloc.nested_parent::<T>() {
            return Some(Ptr {
                offset: idx,
                kind: PtrKind::Nested(parent),
            });
        }
        // The pointers that are cast from integers can't tell if their Value
        // is on the heap, and so they can delete it, as reinterpreted
        // pointers can. The type of the Value is checked first, which is
        // cheaper than upgrading it.
        let ty = alloc.value_type()?;
        let value = || upgrade(alloc.value().unwrap());
        let kind = if ty == TypeId::of::<Box<[T]>>() {
            PtrKind::HeapArray(Rc::downgrade(&value().downcast().unwrap()))
        } else if ty == TypeId::of::<Vec<T>>() {
            PtrKind::HeapVec(Rc::downgrade(&value().downcast().unwrap()))
        } else if ty == TypeId::of::<T>() && idx == 0 {
            PtrKind::HeapSingle(Rc::downgrade(&value().downcast().unwrap()))
        } else {
            return None;
        };
        Some(Ptr { offset: idx, kind })
    }
}

impl<T: ByteRepr> Ptr<Box<[T]>> {
    // Where the elements of the array that the pointer points to are: in the
    // memory of the Value or struct that holds it, or in a buffer of their own
    // if the array is in that of a vector that is not a Value, which doesn't
    // build the storage of such vectors for the parents of every array type.
    #[inline(never)]
    fn array_storage(&self) -> ElemStorage {
        let root = self.slice_root();
        let array = self.borrow_in(&root);
        // The arrays that an array holds are as long as each other.
        let offset = self.offset.wrapping_mul(array.value_byte_size());
        let (alloc, start) = match &self.kind {
            PtrKind::StackArray(weak) | PtrKind::HeapArray(weak) => (OriginalAlloc::slice(weak), 0),
            PtrKind::StackVec(weak) | PtrKind::HeapVec(weak) => (OriginalAlloc::slice(weak), 0),
            // The pointer to an array field holds its byte offset.
            PtrKind::Field(field, _, FieldShape::Single) => {
                let alloc = upgrade(field).original_alloc(field.clone());
                return ElemStorage::In(alloc, self.offset);
            }
            // The arrays of an array field are in the memory of the struct.
            PtrKind::Field(field, start, FieldShape::Array) => {
                let alloc = upgrade(field).original_alloc(field.clone());
                (alloc, *start as usize)
            }
            PtrKind::Nested(parent) => match parent.elem_storage() {
                ElemStorage::In(alloc, start) => (alloc, start),
                ElemStorage::Own(..) => return ElemStorage::own(&**array),
            },
            PtrKind::Field(_, _, FieldShape::Vec) => return ElemStorage::own(&**array),
            // A pointer to an array Value decays to a pointer into it, which
            // has no parent.
            PtrKind::StackSingle(_)
            | PtrKind::HeapSingle(_)
            | PtrKind::Null
            | PtrKind::Reinterpreted(_)
            | PtrKind::Address(_) => unreachable!(),
        };
        ElemStorage::In(alloc, start.wrapping_add(offset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decay_heap_vec_can_be_freed() {
        let p: Ptr<Vec<i32>> = Ptr::alloc(vec![1, 2, 3]);
        let q = p.decay();
        assert_eq!(q.offset(2).read(), 3);
        q.delete();
    }

    #[test]
    fn decay_heap_array_can_be_freed() {
        let p: Ptr<Box<[i32]>> = Ptr::alloc(vec![1, 2, 3].into_boxed_slice());
        let q = p.decay();
        assert_eq!(q.offset(2).read(), 3);
        q.delete();
    }

    #[test]
    fn to_array_is_the_inverse_of_decay() {
        let v: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::from([1, 2, 3])));
        let p: Ptr<Box<[i32]>> = v.as_pointer();
        assert!(matches!(
            p.decay().to_array(3).kind,
            PtrKind::StackSingle(_)
        ));
        assert!(p.decay().to_array(3) == p);
        assert!(Ptr::<i32>::null().to_array(3).is_null());

        let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::from([
            Box::from([1, 2]) as Box<[i32]>,
            Box::from([3, 4]),
        ])));
        let row = m.decay().offset(1);
        assert!(matches!(
            row.decay().to_array(2).kind,
            PtrKind::StackArray(_)
        ));
        assert!(row.decay().to_array(2) == row);
    }

    #[test]
    fn to_array_of_other_elements() {
        let v: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::from([1, 2, 3, 4])));
        // The rows of an array of 2 arrays of 2 elements.
        let rows = v.decay().reinterpret_cast::<u32>().to_array(2);
        assert_eq!(*rows.offset(1).upgrade().deref(), Box::from([3, 4]));
        rows.offset(1).decay().offset(1).write(9);
        rows.with_mut(|row| row[0] = 8);
        assert_eq!(*v.borrow(), Box::from([8, 2, 3, 9]));
        // A part of an array.
        let part = v.decay().offset(1).to_array(2);
        assert_eq!(part.with(|part| part.len()), 2);
        assert_eq!(part.decay().offset(1).read(), 3);
    }

    #[test]
    fn reinterpret_rows() {
        let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::from([
            Box::from([1, 2]) as Box<[i32]>,
            Box::from([3, 4]),
        ])));
        let flat = m.decay().offset(1).reinterpret_cast::<u32>();
        assert_eq!(flat.read(), 3);
        assert_eq!(flat.offset(-1).read(), 2);
    }

    #[test]
    #[should_panic(expected = "ub: invalid delete")]
    fn decay_stack_vec_cannot_be_freed() {
        let v: Value<Vec<i32>> = Rc::new(RefCell::new(vec![1, 2, 3]));
        let p: Ptr<Vec<i32>> = v.as_pointer();
        p.decay().delete();
    }

    #[test]
    #[should_panic(expected = "ub: invalid delete")]
    fn decay_stack_array_cannot_be_freed() {
        let v: Value<Box<[i32]>> = Rc::new(RefCell::new(vec![1, 2, 3].into_boxed_slice()));
        let p: Ptr<Box<[i32]>> = v.as_pointer();
        p.decay().delete();
    }

    #[test]
    #[should_panic(expected = "ub: access at offset 1 of a single object")]
    fn write_past_single_panics() {
        let v: Value<i32> = Rc::new(RefCell::new(1));
        v.as_pointer().offset(1).write(2);
    }

    #[test]
    #[should_panic(expected = "ub: dangling pointer")]
    fn read_dangling_panics() {
        let p = {
            let v: Value<i32> = Rc::new(RefCell::new(1));
            v.as_pointer()
        };
        p.read();
    }

    #[test]
    #[should_panic(expected = "ub: dangling pointer")]
    fn write_dangling_array_panics() {
        let p: Ptr<u8> = Ptr::alloc_array(vec![0u8; 4].into_boxed_slice());
        let q = p.offset(1);
        p.delete();
        q.write(1);
    }

    #[test]
    fn read_write_through_pointer_to_pointer() {
        let a: Value<Box<[i32]>> = Rc::new(RefCell::new(vec![1, 2, 3].into_boxed_slice()));
        let v: Value<Vec<i32>> = Rc::new(RefCell::new(vec![4, 5]));
        let pp: Value<Ptr<i32>> = Rc::new(RefCell::new(a.decay()));
        let pp_ptr = pp.as_pointer();
        pp_ptr.write(pp_ptr.read().offset(2));
        assert_eq!(pp.borrow().read(), 3);
        pp_ptr.read().write(7);
        assert_eq!(a.borrow()[2], 7);
        pp_ptr.write(v.decay().offset(1));
        pp_ptr.read().write(8);
        assert_eq!(*v.borrow(), vec![4, 8]);
    }

    #[test]
    fn reinterpreted_unaligned_access_spans_elements() {
        let p: Ptr<u16> = Ptr::alloc_array(vec![0u16; 4].into_boxed_slice());
        let words = p
            .reinterpret_cast::<u8>()
            .offset(2)
            .reinterpret_cast::<u32>();
        words.write(0xAABBCCDD);
        assert_eq!(words.read(), 0xAABBCCDD);
        let halves: Vec<u16> = (0..4).map(|i| p.offset(i).read()).collect();
        assert_eq!(halves, vec![0, 0xCCDD, 0xAABB, 0]);
        p.delete();
    }

    #[test]
    fn reinterpreted_slice_writeback_encodes_only_partial_elements() {
        #[derive(Clone)]
        struct Word([u8; 4], Rc<std::cell::Cell<usize>>);
        impl ByteRepr for Word {
            fn byte_size() -> usize {
                4
            }
            fn to_bytes(&self, buf: &mut [u8]) {
                self.1.set(self.1.get() + 1);
                buf.copy_from_slice(&self.0);
            }
            fn assign_bytes(&mut self, buf: &[u8]) {
                self.0.copy_from_slice(buf);
            }
        }

        let encodes = Rc::new(std::cell::Cell::new(0));
        let words: Value<Box<[Word]>> = Rc::new(RefCell::new(
            vec![Word([0xA5; 4], encodes.clone()); 3].into_boxed_slice(),
        ));
        let bytes = words.decay().reinterpret_cast::<u8>();
        bytes.with_slice_mut(12, |buf| {
            assert_eq!(buf, &[0xA5; 12]);
            encodes.set(0);
            buf.fill(1);
        });
        assert_eq!(encodes.get(), 0);
        bytes.offset(2).with_slice_mut(8, |buf| {
            assert_eq!(buf, &[1; 8]);
            encodes.set(0);
            buf.fill(2);
        });
        assert_eq!(encodes.get(), 2);
        let words = words.borrow();
        assert_eq!(words[0].0, [1, 1, 2, 2]);
        assert_eq!(words[1].0, [2; 4]);
        assert_eq!(words[2].0, [2, 2, 1, 1]);
    }

    #[test]
    fn reinterpreted_u8_storage_is_read_and_written_bytewise() {
        let p: Ptr<u8> = Ptr::alloc_array(vec![0u8; 16].into_boxed_slice());
        let ints = p.reinterpret_cast::<u32>();
        for i in 0..4 {
            ints.offset(i).write(0x01010101 * (i as u32 + 1));
        }
        assert_eq!(p.offset(5).read(), 0x02);
        assert_eq!(ints.offset(3).read(), 0x04040404);
        // An unaligned view over the same bytes.
        let unaligned = p.offset(1).reinterpret_cast::<u32>();
        assert_eq!(unaligned.read(), 0x02010101);
        p.delete();
    }

    #[test]
    #[should_panic]
    fn reinterpreted_write_past_the_end_panics() {
        let p: Ptr<u32> = Ptr::alloc_array(vec![0u32; 2].into_boxed_slice());
        // A u32 straddling the end of the allocation.
        let q = p
            .reinterpret_cast::<u8>()
            .offset(6)
            .reinterpret_cast::<u32>();
        q.write(1);
    }

    #[test]
    #[should_panic]
    fn reinterpreted_u8_write_past_the_end_panics() {
        let p: Ptr<u8> = Ptr::alloc_array(vec![0u8; 6].into_boxed_slice());
        p.reinterpret_cast::<u32>().offset(1).write(1);
    }

    #[test]
    fn reinterpreted_cast() {
        let p: Ptr<u64> = Ptr::alloc(0x0807060504030201u64);

        // Reinterpreted Ptr views using with/get.
        let bytes: Ptr<u8> = p.reinterpret_cast::<u8>();

        assert_eq!(bytes.read(), 0x01);
        assert_eq!(bytes.offset(3).read(), 0x04);
        assert_eq!(bytes.offset(7).read(), 0x08);

        // Write through original, Ptr reads must see the new data.
        p.write(0xAABBCCDDEEFF1122);
        assert_eq!(bytes.read(), 0x22);
        assert_eq!(bytes.offset(3).read(), 0xEE);
        assert_eq!(bytes.offset(7).read(), 0xAA);

        // Create a second reinterpreted view (u16).
        let words: Ptr<u16> = p.reinterpret_cast::<u16>();

        assert_eq!(words.read(), 0x1122);
        assert_eq!(words.offset(1).read(), 0xEEFF);
        assert_eq!(words.offset(3).read(), 0xAABB);

        // Write through original again. Both views must update.
        p.write(0x0000000000000000);
        assert_eq!(bytes.read(), 0x00);
        assert_eq!(bytes.offset(7).read(), 0x00);
        assert_eq!(words.read(), 0x0000);
        assert_eq!(words.offset(3).read(), 0x0000);

        // Write through byte Ptr, read through word Ptr.
        bytes.write(0xCE);
        bytes.offset(1).write(0xFA);
        assert_eq!(words.read(), 0xFACE);
        assert_eq!(bytes.read(), 0xCE);
        assert_eq!(bytes.offset(3).read(), 0x00);

        // Write through word Ptr, read through byte Ptr.
        words.offset(1).write(0xDEAD);
        assert_eq!(bytes.offset(3).read(), 0xDE);
        assert_eq!(words.offset(1).read(), 0xDEAD);

        // Final state: 0x00000000DEADFACE
        assert_eq!(p.read(), 0x00000000DEADFACE);

        p.delete();
    }
}

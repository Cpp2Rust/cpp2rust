// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ops::Bound;
use std::rc::{Rc, Weak};

use crate::{
    AsPointer, BidirectionalIterator, BidirectionalIteratorUnsafe, ByteRepr, Const, ConstPtr,
    Constructor, ConstructorUnsafe, CopyAssignable, CopyAssignableUnsafe, CopyConstructible,
    CopyConstructibleUnsafe, LessThanComparable, LessThanComparableUnsafe, LvalueRef,
    LvalueRefUnsafe, MoveConstructible, MoveConstructibleUnsafe, ParameterObject, Ptr,
    ReferenceFrom, Value, ZeroInitialization, copy_constructed, copy_constructed_unsafe, cpp_cmp,
    move_constructed, move_constructed_unsafe,
};

impl<K: 'static, V: 'static> ByteRepr for BTreeMap<K, V> {}

// A map keeps a single copy of each key, as C++ does, since copying a key may
// have side effects. Its index points to the keys of the entries, is ordered
// by them with operator< (LessThanComparable), and is searched for a key through a
// pointer to it.
struct MapKey<K: ByteRepr>(ConstPtr<K>);

impl<K: LessThanComparable> Ord for MapKey<K> {
    fn cmp(&self, other: &Self) -> Ordering {
        cpp_cmp(&self.0, &other.0)
    }
}

impl<K: LessThanComparable> PartialOrd for MapKey<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K: LessThanComparable> PartialEq for MapKey<K> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<K: LessThanComparable> Eq for MapKey<K> {}

pub struct MapNode<T> {
    value: Option<Value<T>>,
    prev: Weak<RefCell<MapNode<T>>>,
    next: Weak<RefCell<MapNode<T>>>,
}

impl<T> MapNode<T> {
    pub(crate) fn header() -> Value<Self> {
        let header = Rc::new(RefCell::new(MapNode {
            value: None,
            prev: Weak::new(),
            next: Weak::new(),
        }));
        {
            let mut node = header.borrow_mut();
            node.prev = Rc::downgrade(&header);
            node.next = Rc::downgrade(&header);
        }
        header
    }

    pub(crate) fn next(node: &Value<Self>) -> Value<Self> {
        node.borrow()
            .next
            .upgrade()
            .expect("ub: increment of an invalid map iterator")
    }

    pub(crate) fn prev(node: &Value<Self>) -> Value<Self> {
        node.borrow()
            .prev
            .upgrade()
            .expect("ub: decrement of an invalid map iterator")
    }

    pub(crate) fn value(node: &Value<Self>) -> Ptr<T>
    where
        T: ByteRepr,
    {
        node.borrow()
            .value
            .as_ref()
            .expect("ub: dereference of end iterator")
            .as_pointer()
    }
}

pub struct Map<K: ByteRepr, T> {
    nodes: BTreeMap<MapKey<K>, Value<MapNode<T>>>,
    header: Value<MapNode<T>>,
}

impl<K: ByteRepr, T> crate::ZeroInitialization for Map<K, T> {
    fn zero_init() -> Self {
        Self::default()
    }
}

impl<K: ByteRepr, T> Default for Map<K, T> {
    fn default() -> Self {
        Self {
            nodes: BTreeMap::new(),
            header: MapNode::header(),
        }
    }
}

impl<K: ByteRepr, T: ByteRepr> ByteRepr for Map<K, T> {}

impl<K: ByteRepr, T> crate::IsNothrowMoveConstructible for Map<K, T> {
    type Type = crate::TrueType;
}

impl<K: ByteRepr, T> crate::IsCopyConstructible for Map<K, T> {
    type Type = crate::TrueType;
}

// A map is copied by copying its keys and values, each with its copy
// constructor.
impl<K, V> Constructor<(LvalueRef<Const<Self>>,)> for Map<K, (Value<K>, Value<V>)>
where
    K: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    V: CopyConstructible + ZeroInitialization + ByteRepr,
{
    fn construct(this: Ptr<Self>, (src,): (LvalueRef<Const<Self>>,)) {
        this.write(Self::copied(src.as_pointer()));
    }
}

impl<K, V> Map<K, (Value<K>, Value<V>)>
where
    K: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    V: CopyConstructible + ZeroInitialization + ByteRepr,
{
    fn copied(src: ConstPtr<Self>) -> Self {
        let mut map = Self::default();
        let mut prev = map.header.clone();
        let nodes: Vec<_> = src.with(|src| src.nodes.values().cloned().collect());
        for node in nodes {
            let entry = {
                let node = node.borrow();
                let entry = node
                    .value
                    .as_ref()
                    .expect("map node without a value")
                    .borrow();
                (
                    Rc::new(RefCell::new(copy_constructed(entry.0.as_pointer()))),
                    Rc::new(RefCell::new(copy_constructed(entry.1.as_pointer()))),
                )
            };
            prev = map.link_after(prev, entry);
        }
        map
    }
}

impl<K, V> CopyAssignable for Map<K, (Value<K>, Value<V>)>
where
    K: LessThanComparable + CopyConstructible + ZeroInitialization + ByteRepr,
    V: CopyConstructible + ZeroInitialization + ByteRepr,
{
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        let map = Self::copied(src.as_pointer());
        this.as_pointer().write(map);
        this
    }
}

impl<K: LessThanComparable + Clone + ByteRepr, V: Clone + ByteRepr> Clone
    for Map<K, (Value<K>, Value<V>)>
{
    fn clone(&self) -> Self {
        let mut map = Self::default();
        let mut prev = map.header.clone();
        for node in self.nodes.values() {
            let entry = {
                let node = node.borrow();
                let entry = node
                    .value
                    .as_ref()
                    .expect("map node without a value")
                    .borrow();
                (
                    Rc::new(RefCell::new(entry.0.borrow().clone())),
                    Rc::new(RefCell::new(entry.1.borrow().clone())),
                )
            };
            prev = map.link_after(prev, entry);
        }
        map
    }
}

impl<K: ByteRepr, T> Map<K, T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

impl<K: ByteRepr, T: ByteRepr> Map<K, T> {
    pub fn begin(map: Ptr<Self>) -> BidirectionalIterator<T> {
        BidirectionalIterator::Map(map.with(|map: &Self| MapNode::next(&map.header)))
    }

    pub fn end(map: Ptr<Self>) -> BidirectionalIterator<T> {
        BidirectionalIterator::Map(map.with(|map: &Self| map.header.clone()))
    }
}

type Entry<K, V> = (Value<K>, Value<V>);
type EntryNode<K, V> = Value<MapNode<Entry<K, V>>>;

impl<K: LessThanComparable + ByteRepr, V: ByteRepr> Map<K, Entry<K, V>> {
    fn link_after(
        &mut self,
        prev: Value<MapNode<Entry<K, V>>>,
        entry: Entry<K, V>,
    ) -> Value<MapNode<Entry<K, V>>> {
        let key = MapKey(entry.0.as_pointer().into());
        let next = MapNode::next(&prev);
        let node = Rc::new(RefCell::new(MapNode {
            value: Some(Rc::new(RefCell::new(entry))),
            prev: Rc::downgrade(&prev),
            next: Rc::downgrade(&next),
        }));
        prev.borrow_mut().next = Rc::downgrade(&node);
        next.borrow_mut().prev = Rc::downgrade(&node);
        self.nodes.insert(key, node.clone());
        node
    }

    // The node with the given key, or else the node after which it goes.
    fn search(&self, key: &ConstPtr<K>) -> Result<EntryNode<K, V>, EntryNode<K, V>> {
        let key = MapKey(key.clone());
        match self
            .nodes
            .range((Bound::Unbounded, Bound::Included(&key)))
            .next_back()
        {
            Some((k, node)) if *k == key => Ok(node.clone()),
            Some((_, node)) => Err(node.clone()),
            None => Err(self.header.clone()),
        }
    }

    fn mapped(node: &Value<MapNode<Entry<K, V>>>) -> Ptr<V> {
        node.borrow()
            .value
            .as_ref()
            .expect("map node without a value")
            .borrow()
            .1
            .as_pointer()
    }

    fn insert_after(&mut self, prev: Value<MapNode<Entry<K, V>>>, key: K, value: V) -> Ptr<V> {
        let entry = (Rc::new(RefCell::new(key)), Rc::new(RefCell::new(value)));
        Self::mapped(&self.link_after(prev, entry))
    }

    pub fn get<S>(&self, key: S) -> Option<Value<Entry<K, V>>>
    where
        K: ReferenceFrom<S>,
    {
        let key = K::reference_from(key);
        self.nodes.get(&MapKey(key.as_pointer())).map(|node| {
            node.borrow()
                .value
                .clone()
                .expect("map node without a value")
        })
    }

    fn unlink(node: &Value<MapNode<Entry<K, V>>>) -> Value<MapNode<Entry<K, V>>> {
        let prev = MapNode::prev(node);
        let next = MapNode::next(node);
        prev.borrow_mut().next = Rc::downgrade(&next);
        next.borrow_mut().prev = Rc::downgrade(&prev);
        next
    }
}

// The functions that modify a map take a pointer to it, and borrow it after
// their arguments are evaluated, which may access the map.
impl<K: LessThanComparable + ByteRepr, V: ByteRepr> Map<K, Entry<K, V>> {
    // operator[] with a key that is copied, and a value made by new_value, if
    // inserted.
    pub fn subscript<S>(&mut self, key: S, new_value: impl FnOnce() -> V) -> Ptr<V>
    where
        K: ReferenceFrom<S> + ZeroInitialization + CopyConstructible,
    {
        let key = K::reference_from(key);
        let key = key.as_pointer();
        match self.search(&key) {
            Ok(node) => Self::mapped(&node),
            Err(prev) => self.insert_after(prev, copy_constructed(key), new_value()),
        }
    }

    // operator[] with a key that is moved, and a value made by new_value, if
    // inserted.
    pub fn subscript_move(&mut self, key: Ptr<K>, new_value: impl FnOnce() -> V) -> Ptr<V>
    where
        K: ZeroInitialization + MoveConstructible,
    {
        match self.search(&key.clone().into()) {
            Ok(node) => Self::mapped(&node),
            Err(prev) => self.insert_after(prev, move_constructed(&key), new_value()),
        }
    }

    // emplace and try_emplace: inserts the entry that `entry` makes, unless
    // the map has `key`, and returns an iterator to the entry with the key
    // and whether it was inserted.
    pub fn emplace(
        map: Ptr<Self>,
        key: &ConstPtr<K>,
        entry: impl FnOnce() -> Entry<K, V>,
    ) -> (BidirectionalIterator<Entry<K, V>>, bool) {
        map.with_mut(|map| match map.search(key) {
            Ok(node) => (BidirectionalIterator::Map(node), false),
            Err(prev) => (
                BidirectionalIterator::Map(map.link_after(prev, entry())),
                true,
            ),
        })
    }

    // try_emplace with a key that is copied, and a value made by new_value, if
    // inserted.
    pub fn try_emplace<S>(
        map: Ptr<Self>,
        key: S,
        new_value: impl FnOnce() -> V,
    ) -> (BidirectionalIterator<Entry<K, V>>, bool)
    where
        K: ReferenceFrom<S> + ZeroInitialization + CopyConstructible,
    {
        let key = K::reference_from(key);
        let key = key.as_pointer();
        Self::emplace(map, &key, || {
            (
                Rc::new(RefCell::new(copy_constructed(key.clone()))),
                Rc::new(RefCell::new(new_value())),
            )
        })
    }

    pub fn find<S>(map: Ptr<Self>, key: S) -> BidirectionalIterator<Entry<K, V>>
    where
        K: ReferenceFrom<S>,
    {
        let key = K::reference_from(key);
        BidirectionalIterator::Map(map.with(|map: &Self| {
            let node = map.nodes.get(&MapKey(key.as_pointer()));
            node.unwrap_or(&map.header).clone()
        }))
    }

    pub fn erase(
        map: Ptr<Self>,
        it: ParameterObject<BidirectionalIterator<Entry<K, V>>>,
    ) -> BidirectionalIterator<Entry<K, V>> {
        let node = it
            .as_pointer()
            .with(|BidirectionalIterator::Map(node)| node.clone());
        let key = node
            .borrow()
            .value
            .as_ref()
            .expect("ub: erase of end iterator")
            .borrow()
            .0
            .as_pointer();
        let next = Self::unlink(&node);
        map.with_mut(|map| map.nodes.remove(&MapKey(key.into())));
        BidirectionalIterator::Map(next)
    }

    pub fn erase_key<S>(map: Ptr<Self>, key: S) -> usize
    where
        K: ReferenceFrom<S>,
    {
        let key = K::reference_from(key);
        match map.with_mut(|map| map.nodes.remove(&MapKey(key.as_pointer()))) {
            Some(node) => {
                Self::unlink(&node);
                1
            }
            None => 0,
        }
    }
}

pub struct MapNodeUnsafe<T> {
    value: Option<T>,
    prev: *mut MapNodeUnsafe<T>,
    next: *mut MapNodeUnsafe<T>,
}

impl<T> MapNodeUnsafe<T> {
    fn header() -> Box<Self> {
        let mut header = Box::new(MapNodeUnsafe {
            value: None,
            prev: std::ptr::null_mut(),
            next: std::ptr::null_mut(),
        });
        let ptr: *mut Self = &mut *header;
        header.prev = ptr;
        header.next = ptr;
        header
    }

    pub(crate) fn next(node: *mut Self) -> *mut Self {
        unsafe { (*node).next }
    }

    pub(crate) fn prev(node: *mut Self) -> *mut Self {
        unsafe { (*node).prev }
    }

    pub(crate) fn value(node: *mut Self) -> *mut T {
        unsafe {
            (*node)
                .value
                .as_mut()
                .expect("ub: dereference of end iterator") as *mut T
        }
    }
}

// The index of an MapUnsafe points to the keys of the entries, which are in
// the nodes, so that each key has a single copy, as in Map.
struct UnsafeMapKey<K>(*const K);

impl<K: LessThanComparableUnsafe> Ord for UnsafeMapKey<K> {
    fn cmp(&self, other: &Self) -> Ordering {
        unsafe {
            if K::is_less(
                LvalueRefUnsafe::<Const<K>>::bind(self.0),
                LvalueRefUnsafe::<Const<K>>::bind(other.0),
            ) {
                Ordering::Less
            } else if K::is_less(
                LvalueRefUnsafe::<Const<K>>::bind(other.0),
                LvalueRefUnsafe::<Const<K>>::bind(self.0),
            ) {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        }
    }
}

impl<K: LessThanComparableUnsafe> PartialOrd for UnsafeMapKey<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K: LessThanComparableUnsafe> PartialEq for UnsafeMapKey<K> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<K: LessThanComparableUnsafe> Eq for UnsafeMapKey<K> {}

pub struct MapUnsafe<K, T> {
    nodes: BTreeMap<UnsafeMapKey<K>, Box<MapNodeUnsafe<T>>>,
    header: Box<MapNodeUnsafe<T>>,
}

impl<K, T> Default for MapUnsafe<K, T> {
    fn default() -> Self {
        Self {
            nodes: BTreeMap::new(),
            header: MapNodeUnsafe::header(),
        }
    }
}

impl<K: 'static, T: 'static> ByteRepr for MapUnsafe<K, T> {}

impl<K, T> crate::ZeroInitializationUnsafe for MapUnsafe<K, T> {
    unsafe fn zero_init() -> Self {
        Self::default()
    }
}

impl<K, T> crate::IsNothrowMoveConstructible for MapUnsafe<K, T> {
    type Type = crate::TrueType;
}

impl<K, T> crate::IsCopyConstructible for MapUnsafe<K, T> {
    type Type = crate::TrueType;
}

impl<K: LessThanComparableUnsafe + CopyConstructibleUnsafe, V: CopyConstructibleUnsafe>
    MapUnsafe<K, (K, V)>
{
    // A copy of the map, which copies its keys and values, each with its copy
    // constructor.
    unsafe fn copied(&self) -> Self {
        let mut map = Self::default();
        let mut prev = map.header_ptr();
        for node in self.nodes.values() {
            let (key, value) = node.value.as_ref().expect("map node without a value");
            let entry = unsafe { (copy_constructed_unsafe(key), copy_constructed_unsafe(value)) };
            prev = map.link_after(prev, entry);
        }
        map
    }
}

impl<K: LessThanComparableUnsafe + CopyConstructibleUnsafe, V: CopyConstructibleUnsafe>
    ConstructorUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for MapUnsafe<K, (K, V)>
{
    unsafe fn construct(this: *mut Self, (src,): (LvalueRefUnsafe<Const<Self>>,)) {
        let src = src.as_const_ptr();
        unsafe { std::ptr::write(this, (*src).copied()) }
    }
}

impl<K: LessThanComparableUnsafe + CopyConstructibleUnsafe, V: CopyConstructibleUnsafe>
    CopyAssignableUnsafe for MapUnsafe<K, (K, V)>
{
    unsafe fn copy_assign(
        this: LvalueRefUnsafe<Self>,
        src: LvalueRefUnsafe<Const<Self>>,
    ) -> LvalueRefUnsafe<Self> {
        let src = src.as_const_ptr();
        unsafe { *this.as_ptr() = (*src).copied() };
        this
    }
}

impl<K: LessThanComparableUnsafe + Clone, V: Clone> Clone for MapUnsafe<K, (K, V)> {
    fn clone(&self) -> Self {
        let mut map = Self::default();
        let mut prev = map.header_ptr();
        for node in self.nodes.values() {
            let entry = node.value.clone().expect("map node without a value");
            prev = map.link_after(prev, entry);
        }
        map
    }
}

impl<K, T> MapUnsafe<K, T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    fn header_ptr(&self) -> *mut MapNodeUnsafe<T> {
        &*self.header as *const MapNodeUnsafe<T> as *mut MapNodeUnsafe<T>
    }

    pub fn begin(&self) -> BidirectionalIteratorUnsafe<T> {
        BidirectionalIteratorUnsafe::Map(MapNodeUnsafe::next(self.header_ptr()))
    }

    pub fn end(&self) -> BidirectionalIteratorUnsafe<T> {
        BidirectionalIteratorUnsafe::Map(self.header_ptr())
    }
}

type UnsafeEntryNode<K, V> = *mut MapNodeUnsafe<(K, V)>;

impl<K: LessThanComparableUnsafe, V> MapUnsafe<K, (K, V)> {
    fn link_after(
        &mut self,
        prev: *mut MapNodeUnsafe<(K, V)>,
        entry: (K, V),
    ) -> *mut MapNodeUnsafe<(K, V)> {
        let next = MapNodeUnsafe::next(prev);
        let mut node = Box::new(MapNodeUnsafe {
            value: Some(entry),
            prev,
            next,
        });
        let ptr: *mut MapNodeUnsafe<(K, V)> = &mut *node;
        unsafe {
            (*prev).next = ptr;
            (*next).prev = ptr;
        }
        let key = UnsafeMapKey(unsafe { &(*MapNodeUnsafe::value(ptr)).0 });
        self.nodes.insert(key, node);
        ptr
    }

    // The node with the given key, or else the node after which it goes.
    fn search(&self, key: &K) -> Result<UnsafeEntryNode<K, V>, UnsafeEntryNode<K, V>> {
        let key = UnsafeMapKey(key);
        match self.nodes.range(..=&key).next_back() {
            Some((k, node)) => {
                let node = &**node as *const MapNodeUnsafe<(K, V)> as *mut MapNodeUnsafe<(K, V)>;
                if *k == key { Ok(node) } else { Err(node) }
            }
            None => Err(self.header_ptr()),
        }
    }

    fn mapped(node: *mut MapNodeUnsafe<(K, V)>) -> *mut V {
        unsafe { &raw mut (*MapNodeUnsafe::value(node)).1 }
    }

    // operator[] with a key that is copied, and a value made by new_value, if
    // inserted.
    pub fn subscript(&mut self, key: &K, new_value: impl FnOnce() -> V) -> *mut V
    where
        K: CopyConstructibleUnsafe,
    {
        match self.search(key) {
            Ok(node) => Self::mapped(node),
            Err(prev) => {
                let key = unsafe { copy_constructed_unsafe(key) };
                Self::mapped(self.link_after(prev, (key, new_value())))
            }
        }
    }

    /// operator[] with a key that is moved, and a value made by new_value, if
    /// inserted.
    ///
    /// # Safety
    /// `key` must point to a live key.
    pub unsafe fn subscript_move(&mut self, key: *mut K, new_value: impl FnOnce() -> V) -> *mut V
    where
        K: MoveConstructibleUnsafe,
    {
        match self.search(unsafe { &*key }) {
            Ok(node) => Self::mapped(node),
            Err(prev) => {
                let key = unsafe { move_constructed_unsafe(key) };
                Self::mapped(self.link_after(prev, (key, new_value())))
            }
        }
    }

    // emplace and try_emplace: inserts the entry, unless the map has its key,
    // and returns an iterator to the entry with the key and whether it was
    // inserted.
    pub fn emplace(&mut self, entry: (K, V)) -> (BidirectionalIteratorUnsafe<(K, V)>, bool) {
        match self.search(&entry.0) {
            Ok(node) => (BidirectionalIteratorUnsafe::Map(node), false),
            Err(prev) => (
                BidirectionalIteratorUnsafe::Map(self.link_after(prev, entry)),
                true,
            ),
        }
    }

    pub fn try_emplace(
        &mut self,
        key: K,
        new_value: impl FnOnce() -> V,
    ) -> (BidirectionalIteratorUnsafe<(K, V)>, bool) {
        match self.search(&key) {
            Ok(node) => (BidirectionalIteratorUnsafe::Map(node), false),
            Err(prev) => (
                BidirectionalIteratorUnsafe::Map(self.link_after(prev, (key, new_value()))),
                true,
            ),
        }
    }

    pub fn get(&self, key: &K) -> Option<*mut (K, V)> {
        self.nodes.get(&UnsafeMapKey(key)).map(|node| {
            MapNodeUnsafe::value(
                &**node as *const MapNodeUnsafe<(K, V)> as *mut MapNodeUnsafe<(K, V)>,
            )
        })
    }

    pub fn find(&self, key: &K) -> BidirectionalIteratorUnsafe<(K, V)> {
        match self.nodes.get(&UnsafeMapKey(key)) {
            Some(node) => BidirectionalIteratorUnsafe::Map(
                &**node as *const MapNodeUnsafe<(K, V)> as *mut MapNodeUnsafe<(K, V)>,
            ),
            None => self.end(),
        }
    }

    fn unlink(node: *mut MapNodeUnsafe<(K, V)>) -> *mut MapNodeUnsafe<(K, V)> {
        let prev = MapNodeUnsafe::prev(node);
        let next = MapNodeUnsafe::next(node);
        unsafe {
            (*prev).next = next;
            (*next).prev = prev;
        }
        next
    }

    pub fn erase(
        &mut self,
        it: &BidirectionalIteratorUnsafe<(K, V)>,
    ) -> BidirectionalIteratorUnsafe<(K, V)> {
        let BidirectionalIteratorUnsafe::Map(node) = *it;
        let key = UnsafeMapKey(unsafe { &(*MapNodeUnsafe::value(node)).0 });
        let next = Self::unlink(node);
        self.nodes.remove(&key);
        BidirectionalIteratorUnsafe::Map(next)
    }

    pub fn erase_key(&mut self, key: &K) -> usize {
        match self.nodes.remove(&UnsafeMapKey(key)) {
            Some(mut node) => {
                Self::unlink(&mut *node);
                1
            }
            None => 0,
        }
    }
}

crate::constructor::impl_copy_by_clone!(<K, V> BTreeMap<K, V>);
crate::constructor::impl_copy_construct_by_clone!(<K, V> BTreeMap<K, V>);
crate::constructor::impl_move_by_take!(
    <K, V> BTreeMap<K, V>,
    <K: ByteRepr, T> Map<K, T>,
    <K, T> MapUnsafe<K, T>,
);

// TODO: destroy the elements; this destructor does nothing.
impl<K: 'static, V: 'static> crate::Destructible for BTreeMap<K, V> {
    fn destroy(_this: LvalueRef<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K, V> crate::DestructibleUnsafe for BTreeMap<K, V> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K: ByteRepr, T: ByteRepr> crate::Destructible for Map<K, T> {
    fn destroy(_this: LvalueRef<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K: ByteRepr, T> crate::DestructibleUnsafe for Map<K, T> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K, T> crate::Destructible for MapUnsafe<K, T>
where
    Self: ByteRepr,
{
    fn destroy(_this: LvalueRef<Self>) {}
}

// TODO: destroy the elements; this destructor does nothing.
impl<K, T> crate::DestructibleUnsafe for MapUnsafe<K, T> {
    unsafe fn destroy(_this: LvalueRefUnsafe<Self>) {}
}

// TODO: remove me.
pub fn map_emplace_constructed<T, A, O, Args>(args: Args) -> T
where
    T: crate::Cpp17EmplaceConstructible<A, Args, O> + ZeroInitialization,
    A: ByteRepr + ZeroInitialization,
{
    let alloc: Value<A> = Rc::new(RefCell::new(A::zero_init()));
    let dst: Value<T> = Rc::new(RefCell::new(T::zero_init()));
    <T as crate::Cpp17EmplaceConstructible<A, Args, O>>::emplace_construct(
        LvalueRef::bind(alloc.as_pointer()),
        dst.as_pointer(),
        args,
    );
    Rc::try_unwrap(dst).ok().unwrap().into_inner()
}

// TODO: remove me.
/// # Safety
/// `args` refer to live objects.
pub unsafe fn map_emplace_constructed_unsafe<T, A, O, Args>(args: Args) -> T
where
    T: crate::Cpp17EmplaceConstructibleUnsafe<A, Args, O> + crate::ZeroInitializationUnsafe,
    A: crate::ZeroInitializationUnsafe,
{
    unsafe {
        let mut alloc = A::zero_init();
        let mut dst = T::zero_init();
        <T as crate::Cpp17EmplaceConstructibleUnsafe<A, Args, O>>::emplace_construct(
            LvalueRefUnsafe::bind(&raw mut alloc),
            &raw mut dst,
            args,
        );
        dst
    }
}

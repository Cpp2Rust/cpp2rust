// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <cstddef>
#include <iterator>
#include <memory>
#include <utility>
#include <vector>

// An allocator without any of the optional members.
template <class T> struct Alloc {
  using value_type = T;

  int id = 0;

  T *allocate(std::size_t n) {
    std::allocator<T> a;
    return a.allocate(n);
  }

  void deallocate(T *p, std::size_t n) {
    std::allocator<T> a;
    a.deallocate(p, n);
  }
};

template <class T> bool operator==(const Alloc<T> &a, const Alloc<T> &b) {
  return a.id == b.id;
}

int defaults = 0;
int copies = 0;
int moves = 0;
int destroyed = 0;

struct Counted {
  int v;

  Counted() : v(7) { ++defaults; }
  Counted(const Counted &other) : v(other.v) { ++copies; }
  Counted(Counted &&other) noexcept : v(other.v) {
    other.v = 0;
    ++moves;
  }
  ~Counted() { ++destroyed; }
};

void reset() { defaults = copies = moves = destroyed = 0; }

// N4950 [allocator.traits.members]/6: construct(a, p, args...) invokes
// construct_at(p, args...) if a.construct(p, args...) is not well-formed.
namespace p6_construct_without_member {
void test() {
  reset();
  std::vector<Counted, Alloc<Counted>> v(2);
  assert(defaults == 2 && copies == 0 && moves == 0);
  assert(v[0].v == 7 && v[1].v == 7);

  v.reserve(8);
  reset();
  v.resize(3);
  assert(defaults == 1 && copies == 0 && moves == 0);

  Counted c;
  c.v = 5;
  reset();
  v.push_back(c);
  assert(defaults == 0 && copies == 1 && moves == 0);
  assert(v[3].v == 5 && c.v == 5);

  v.push_back(std::move(c));
  assert(defaults == 0 && copies == 1 && moves == 1);
  assert(v[4].v == 5 && c.v == 0);

  int src[] = {1, 2, 3};
  std::vector<long, Alloc<long>> w(src, src + 3);
  w.insert(w.begin(), src, src + 2);
  assert(w.size() == 5 && w[0] == 1 && w[1] == 2 && w[4] == 3);
}
} // namespace p6_construct_without_member

// N4950 [allocator.traits.members]/7: destroy(a, p) invokes destroy_at(p) if
// a.destroy(p) is not well-formed.
namespace p7_destroy_without_member {
void test() {
  {
    std::vector<Counted, Alloc<Counted>> v(3);
    reset();
    v.pop_back();
    assert(destroyed == 1);
    v.resize(1);
    assert(destroyed == 2);
  }
  assert(destroyed == 3);
}
} // namespace p7_destroy_without_member

// N4950 [allocator.traits.members]/8: max_size(a) is
// numeric_limits<size_type>::max() / sizeof(value_type) if a.max_size() is not
// well-formed.
namespace p8_max_size_without_member {
void test() {
  Alloc<int> a;
  assert(std::allocator_traits<Alloc<int>>::max_size(a) ==
         static_cast<std::size_t>(-1) / sizeof(int));
}
} // namespace p8_max_size_without_member

// N4950 [allocator.traits.members]/9:
// select_on_container_copy_construction(rhs) is rhs if
// rhs.select_on_container_copy_construction() is not well-formed.
namespace p9_select_without_member {
void test() {
  Alloc<int> a;
  a.id = 3;
  Alloc<int> b =
      std::allocator_traits<Alloc<int>>::select_on_container_copy_construction(
          a);
  assert(b.id == 3);

  std::vector<int, Alloc<int>> v(a);
  v.push_back(1);
  std::vector<int, Alloc<int>> u(v);
  assert(u.get_allocator().id == 3);
  assert(u.size() == 1 && u[0] == 1);
}
} // namespace p9_select_without_member

int allocator_constructed = 0;
int allocator_destroyed = 0;

// An allocator with all the optional members.
template <class T> struct FullAlloc {
  using value_type = T;

  int id = 0;

  T *allocate(std::size_t n) { return new T[n]; }

  void deallocate(T *p, std::size_t n) { delete[] p; }

  void construct(T *p, const T &value) {
    ++allocator_constructed;
    *p = value;
  }

  void destroy(T *p) { ++allocator_destroyed; }

  std::size_t max_size() const { return 100; }

  FullAlloc select_on_container_copy_construction() const {
    FullAlloc a;
    a.id = id + 1;
    return a;
  }
};

template <class T>
bool operator==(const FullAlloc<T> &a, const FullAlloc<T> &b) {
  return a.id == b.id;
}

// N4950 [allocator.traits.members]/6: construct(a, p, args...) calls
// a.construct(p, args...) if that is well-formed.
namespace p6_construct_member {
struct Input {
  using iterator_category = std::input_iterator_tag;
  using value_type = int;
  using difference_type = std::ptrdiff_t;
  using pointer = int *;
  using reference = int &;

  int *p;

  int &operator*() const { return *p; }

  Input &operator++() {
    ++p;
    return *this;
  }

  Input operator++(int) {
    Input old = *this;
    ++p;
    return old;
  }

  bool operator==(const Input &other) const { return p == other.p; }

  bool operator!=(const Input &other) const { return p != other.p; }
};

void test() {
  std::vector<int, FullAlloc<int>> v;
  v.reserve(2);
  allocator_constructed = 0;
  int x = 5;
  v.push_back(x);
  assert(v[0] == 5);
  assert(allocator_constructed == 1);

  int src[] = {1, 2, 3};
  allocator_constructed = 0;
  std::vector<int, FullAlloc<int>> w(src, src + 3);
  assert(w.size() == 3 && w[0] == 1 && w[2] == 3);
  assert(allocator_constructed == 3);

  w.reserve(8);
  allocator_constructed = 0;
  w.insert(w.end(), src, src + 2);
  assert(w.size() == 5 && w[3] == 1 && w[4] == 2);
  assert(allocator_constructed == 2);

  allocator_constructed = 0;
  w.insert(w.end(), Input{src}, Input{src + 3});
  assert(w.size() == 8 && w[5] == 1 && w[7] == 3);
  assert(allocator_constructed == 3);
}
} // namespace p6_construct_member

// N4950 [allocator.traits.members]/6: T does not have to be constructible from
// args if a.construct(p, args...) is well-formed.
namespace p6_construct_member_not_constructible {
struct Point {
  int x;
  Point() = default;
};

template <class T> struct PointAlloc {
  using value_type = T;

  T *allocate(std::size_t n) { return new T[n]; }

  void deallocate(T *p, std::size_t n) { delete[] p; }

  void construct(T *p, int x) { p->x = x; }
};

template <class T>
bool operator==(const PointAlloc<T> &, const PointAlloc<T> &) {
  return true;
}

void test() {
  static_assert(!std::is_constructible<Point, int &>::value, "");
  int src[] = {1, 2, 3};
  std::vector<Point, PointAlloc<Point>> v(src, src + 3);
  assert(v.size() == 3);
  assert(v[0].x == 1 && v[1].x == 2 && v[2].x == 3);
  Point p;
  p.x = 4;
  v.push_back(p);
  assert(v.size() == 4 && v[0].x == 1 && v[3].x == 4);
}
} // namespace p6_construct_member_not_constructible

// N4950 [allocator.traits.members]/7: destroy(a, p) calls a.destroy(p) if that
// is well-formed.
namespace p7_destroy_member {
void test() {
  std::vector<int, FullAlloc<int>> v;
  int x = 5;
  v.push_back(x);
  allocator_destroyed = 0;
  v.pop_back();
  assert(allocator_destroyed == 1);
}
} // namespace p7_destroy_member

// N4950 [allocator.traits.members]/8: max_size(a) is a.max_size() if that is
// well-formed.
namespace p8_max_size_member {
void test() {
  std::vector<int, FullAlloc<int>> v;
  assert(v.max_size() == 100);
}
} // namespace p8_max_size_member

// N4950 [allocator.traits.members]/9:
// select_on_container_copy_construction(rhs) is
// rhs.select_on_container_copy_construction() if that is well-formed.
namespace p9_select_member {
void test() {
  std::vector<int, FullAlloc<int>> v;
  std::vector<int, FullAlloc<int>> u(v);
  assert(u.get_allocator().id == 1);
}
} // namespace p9_select_member

int main() {
  p6_construct_without_member::test();
  p7_destroy_without_member::test();
  p8_max_size_without_member::test();
  p9_select_without_member::test();
  p6_construct_member::test();
  p6_construct_member_not_constructible::test();
  p7_destroy_member::test();
  p8_max_size_member::test();
  p9_select_member::test();
  return 0;
}

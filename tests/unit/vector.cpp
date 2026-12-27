#include <assert.h>
#include <utility>
#include <vector>

struct S {
  int x;
};

void copy(std::vector<int> copy_vector) {}

struct Foo {
  std::vector<int> a;
  std::vector<int> b;
};

// Implicitly constructed from int.
struct Wrapped {
  int v;
  Wrapped(int v) : v(v) {}
};

static void exchange(std::vector<int> &x, std::vector<int> &y) { x.swap(y); }

static void assign_lists() {
  std::vector<int> v = {1, 2};
  v = {v[1], v[0], 7};
  assert(v.size() == 3 && v[0] == 2 && v[1] == 1 && v[2] == 7);
  std::vector<int> &assigned = (v = {5, 6});
  assigned.push_back(8);
  assert(v.size() == 3 && v[2] == 8);
}

int main() {
  assign_lists();
  std::vector<int> v1;
  assert(v1.size() == 0);
  assert(v1.empty());
  v1.push_back(1);
  assert(!v1.empty());
  v1.pop_back();
  assert(v1.empty());
  auto s1 = v1.size();
  v1.resize(100);
  assert(v1.size() == 100);
  assert(v1[99] == 0);
  v1[0] = 40;
  v1[99] = 50;
  assert(v1[0] == 40);
  assert(v1[99] == 50);
  std::vector<int> v2;
  assert(v2.size() == 0);
  v2.push_back(1);
  v2.push_back(2);
  v2.push_back(3);
  assert(v2.size() == 3);
  v2.erase(v2.begin());
  assert(v2.size() == 2);
  assert(v2[0] == 2);
  assert(v2[1] == 3);
  v2.insert(v2.begin(), 100);
  copy(v2);
  assert(v2.size() == 3);
  assert(v2[0] == 100);
  assert(v2[1] == 2);
  assert(v2[2] == 3);
  int x = 7;
  v2.insert(v2.begin() + 1, x);
  assert(v2.size() == 4);
  assert(v2[0] == 100);
  assert(v2[1] == 7);
  assert(v2[2] == 2);
  v2.insert(v2.end(), 2, 9);
  assert(v2.size() == 6);
  assert(v2[4] == 9);
  assert(v2[5] == 9);
  v2.insert(v2.begin() + 2, {11, 12, 13});
  assert(v2.size() == 9);
  assert(v2[1] == 7);
  assert(v2[2] == 11);
  assert(v2[3] == 12);
  assert(v2[4] == 13);
  assert(v2[5] == 2);
  assert(v2[8] == 9);
  std::vector<int> src{21, 22};
  v2.insert(v2.begin(), src.begin(), src.end());
  assert(v2.size() == 11);
  assert(v2[0] == 21);
  assert(v2[1] == 22);
  assert(v2[2] == 100);
  v2.erase(v2.begin());
  v2.erase(v2.begin());
  for (int i = 0; i < 4; ++i)
    v2.erase(v2.begin() + 1);
  v2.pop_back();
  v2.pop_back();
  assert(v2.size() == 3);
  assert(v2[0] == 100);
  assert(v2[1] == 2);
  assert(v2[2] == 3);
  auto s2 = v2.size();
  std::vector<int> v3(100, 1);
  assert(v3.size() == 100);
  for (int i = 0; i < 100; ++i)
    assert(v3[i] == 1);
  std::vector<int *> v4(100);
  assert(v4.size() == 100);
  for (unsigned i = 0; i < v4.size(); ++i)
    assert(v4[i] == nullptr);
  std::vector<const int *> v5(100);
  assert(v5.size() == 100);
  for (unsigned i = 0; i < v5.size(); ++i)
    assert(v5[i] == nullptr);
  std::vector<double> v6(s2, 2.0);
  assert(v6.size() == s2);
  for (unsigned i = 0; i < s2; ++i)
    assert(v6[i] == 2.0);
  std::vector<std::pair<const int *, int>> v7(200);
  assert(v7.size() == 200);
  for (unsigned i = 0; i < 200; ++i)
    assert(v7[i].first == nullptr && v7[i].second == 0);
  const double *p1 = v6.data();
  assert(*p1 == 2.0);
  int *p2 = v3.data();
  assert(*p2 == 1);
  assert(v3[0] == 1);
  assert(v3[1] == 1);
  *p2 = 99.0;
  assert(*p2 == 99);
  assert(v3[0] == 99);
  assert(v3[1] == 1);
  ++p2;
  *p2 = 98;
  assert(v3[0] == 99);
  assert(v3[1] == 98);
  assert(v3.capacity() == 100);
  assert(v3.size() == 100);
  v3.reserve(200);
  assert(v3.capacity() == 200);
  assert(v3.size() == 100);
  v3.reserve(50);
  assert(v3.capacity() == 200);
  assert(v3.size() == 100);
  v3.reserve(200);
  assert(v3.capacity() == 200);
  assert(v3.size() == 100);
  v3.reserve(201);
  assert(v3.capacity() == 201);
  assert(v3.size() == 100);
  assert(v2.back() == 3);
  assert(v3.back() == 1);
  assert(v4.back() == nullptr);
  assert(v5.back() == nullptr);
  assert(v6.back() == 2.0);
  double &ref0 = v6.back();
  ref0 = 5.0;
  assert(v6.back() == 5.0);
  double x0 = v6.back();
  assert(x0 == 5.0);
  x0 = 6.0;
  assert(v6.back() == 5.0);
  int idx = 0;
  assert(v6.at(idx) == 2.0);
  assert(v6.at(s2 - 1) == 5.0);
  double &ref1 = v6.at(s2 - 1);
  ref1 += 1.5;
  assert(v6.at(s2 - 1) == 6.5);
  double x1 = v6.at(s2 - 1);
  assert(x1 == 6.5);
  x1 -= 1.5;
  assert(v6.at(s2 - 1) == 6.5);
  assert(s1 + s2 + v2.at(0) == 103);

  S a{1};
  S *pa = &a;
  std::vector<S *const *> v8;
  v8.push_back(&pa);
  assert((*v8[0])->x == 1);

  S **ppa = &pa;
  std::vector<S ***> v9;
  v9.push_back(&ppa);
  (**v9[0])->x = 2;
  assert(a.x == 2);

  std::vector<int> v10 = {1, 2, 3};
  std::vector<int> v11 = {4};
  v10.swap(v11);
  assert(v10.size() == 1 && v10[0] == 4 && v11.size() == 3 && v11[2] == 3);
  Foo foo;
  foo.a.push_back(5);
  foo.b.push_back(6);
  foo.b.push_back(7);
  foo.a.swap(foo.b);
  assert(foo.a.size() == 2 && foo.a[1] == 7 && foo.b[0] == 5);
  exchange(foo.a, v10);
  assert(foo.a.size() == 1 && foo.a[0] == 4 && v10[1] == 7);

  std::vector<int> v12;
  int moved = 5;
  v12.push_back(std::move(moved));
  assert(v12[0] == 5 && moved == 5);
  std::vector<int *> v13;
  int *moved_ptr = &moved;
  v13.push_back(std::move(moved_ptr));
  assert(v13[0] == &moved && moved_ptr == &moved);
  std::vector<int> v14 = {1, 2, 3};
  v14.at(0) = v14.at(1) + v14.back();
  v14.front() += 1;
  assert(v14[0] == 6 && v14.at(2) == 3);
  std::vector<int> v15 = {1, 2, 3};
  int &front = v15.front();
  front += 1;
  std::vector<int> *vp = &v15;
  vp->back() = vp->at(0);
  int *last = &vp->back();
  *last += 1;
  assert(v15[0] == 2 && v15[2] == 3);
  // Inserting into a full vector reallocates; the iterator is to the new
  // element.
  std::vector<int> v16 = {1, 2, 3, 4, 5, 6, 7, 8};
  std::vector<int> after_v16 = {0};
  auto inserted = v16.insert(v16.begin() + 1, 7);
  *inserted += 1;
  int nine = 9;
  auto inserted_copy = v16.insert(v16.begin(), nine);
  *inserted_copy += 1;
  assert(v16[0] == 10 && v16[2] == 8 && after_v16[0] == 0);
  {
    // Ranges whose elements are converted to the elements of the vector.
    int ints[3] = {1, 2, 3};
    std::vector<long> longs = {10, 20};
    auto pos = longs.insert(longs.begin() + 1, ints, ints + 3);
    assert(longs.size() == 5 && *pos == 1 && longs[3] == 3 && longs[4] == 20);
    std::vector<int> more = {4, 5};
    longs.insert(longs.end(), more.begin(), more.end());
    assert(longs.size() == 7 && longs[6] == 5);
    std::vector<double> doubles;
    doubles.insert(doubles.begin(), ints, ints + 2);
    assert(doubles.size() == 2 && doubles[1] == 2.0);
    std::vector<Wrapped> wrapped;
    wrapped.insert(wrapped.begin(), ints, ints + 3);
    assert(wrapped.size() == 3 && wrapped[2].v == 3);
    std::vector<int> same = {7};
    same.insert(same.begin(), more.begin(), more.end());
    assert(same.size() == 3 && same[0] == 4 && same[2] == 7);
  }
  return 0;
}

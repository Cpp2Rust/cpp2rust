#include <algorithm>
#include <cassert>
#include <map>
#include <vector>

struct P {
  int x;
  bool operator==(const P &o) const { return x == o.x; }
};

void find_and_fill_scalars() {
  int x = 6;
  std::vector<int> v(4);
  std::fill(v.begin(), v.end(), x);
  v[2] = 1;
  x = 1;
  assert(std::find(v.begin(), v.end(), x) == v.begin() + 2);
  assert(std::find(v.begin(), v.end(), v[3]) == v.begin());
}

int main() {
  std::vector<int> v;
  v.push_back(1);
  v.push_back(2);
  v.push_back(3);
  auto v_begin = v.begin();
  auto v_end = v.end();
  auto it = std::find(v_begin, v_end, 2);
  bool v_result_true = it != v.end();
  std::map<int, double> m;
  m[1] = 1;
  m[2] = 2;
  m[3] = 3;
  auto m_begin = m.begin();
  auto m_end = m.end();
  bool m_result_true = m_begin != m_end;
  assert(v_result_true && m_result_true &&
         std::find(v.begin(), v.begin(), 2) == v.begin());
  std::vector<int> w = {1, 2, 3, 4, 5};
  assert(std::find(w.begin() + 2, w.end(), 4) == w.begin() + 3);
  assert(std::find(w.begin() + 2, w.end(), 1) == w.end());
  assert(std::find(w.begin() + 2, w.begin() + 4, 5) == w.begin() + 4);
  std::vector<P> p = {P{0}, P{1}, P{2}};
  assert(std::find(p.begin(), p.end(), P{1}) == p.begin() + 1);
  find_and_fill_scalars();
  return 0;
}

#include <cassert>
#include <deque>
#include <string>
#include <vector>

static void push(std::vector<std::string> &v, const std::string &s) {
  v.push_back(s);
}

int main() {
  std::vector<std::deque<std::vector<std::string>>> v;
  v.emplace_back();
  v.emplace_back();

  std::vector<std::string> row;
  row.push_back("a");
  row.push_back("bc");
  v[0].push_back(row);
  row.push_back("def");
  v[1].push_back(row);
  v[1].emplace_back();
  v[1].back().push_back(v[0].front()[1] + "x");

  assert(v[0].front().size() == 2);
  assert(v[1].front().size() == 3 && v[1].front()[2] == "def");
  assert(v[1].back()[0] == "bcx");

  auto copy = v;
  copy[0].front()[0] = std::string("z");
  v[0].front()[1].at(0) = 'B';
  assert(v[0].front()[0] == "a" && copy[0].front()[0] == "z");
  assert(v[0].front()[1] == "Bc" && copy[0].front()[1] == "bc");

  v[1].pop_front();
  assert(v[1].front()[0] == "bcx");
  assert(copy[1].front().size() == 3);
  assert(row.size() == 3);

  std::deque<int> d;
  int first = 1;
  int last = 2;
  d.push_back(first);
  d.push_back(last);
  std::deque<int>::reference r = d.front();
  r = 5;
  std::deque<int>::const_reference c = d.back();
  assert(d.front() == 5 && c == 2);
  std::deque<int> ints = d;
  ints.front() = 7;
  assert(ints.front() == 7 && ints.back() == 2 && d.front() == 5);

  std::string text = "text";
  push(row, text);
  text[0] = 'n';
  push(row, text);
  push(row, row[3]);
  assert(row.size() == 6 && row[3] == "text" && row[4] == "next");
  assert(row[5] == "text" && row[5].size() == 4);
  return 0;
}

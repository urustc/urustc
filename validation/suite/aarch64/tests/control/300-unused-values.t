declare global @absent

global @cell = {
  i64 3
  i64 4
}

function @main() -> i64 [role=entry] {
  block ^entry:
    %absent = addr @absent
    %second = index i64 %absent, 1
    %number = load i64 %second
    %twice = binary add i64 %number, %number
    %base = addr @cell
    %place = index i64 %base, 1
    %value = load i64 %place
    %ok = cmp eq i64 %value, 4
    branch %ok, ^good, ^bad

  block ^good:
    return i64 0

  block ^bad:
    %same = cmp eq i64 %value, 3
    return i64 1
}

"""Check accidental bit upsets in widened, unsigned encoded arithmetic."""

WIDTH = 9
MAX_SUM = 126


def encode(value):
    return 3 * value


def accepts(word):
    return 0 <= word <= encode(MAX_SUM) and word % 3 == 0


def check():
    codebook = {encode(value) for value in range(MAX_SUM + 1)}
    for word in range(1 << WIDTH):
        assert accepts(word) == (word in codebook)

    clean = singles = doubles = undetected = 0
    for left in range(64):
        for right in range(64):
            word = encode(left) + encode(right)
            assert word == encode(left + right)
            assert accepts(word)
            clean += 1
            for i in range(WIDTH):
                assert not accepts(word ^ (1 << i))
                singles += 1
                for j in range(i + 1, WIDTH):
                    doubles += 1
                    if accepts(word ^ (1 << i) ^ (1 << j)):
                        undetected += 1
    assert undetected > 0
    print(f"clean={clean} single_detected={singles} "
          f"double_checked={doubles} double_undetected={undetected}")


if __name__ == "__main__":
    check()

// Check accidental bit upsets in widened, unsigned encoded arithmetic.
const WIDTH: u16 = 9;
const MAX_SUM: u16 = 126;

fn encode(value: u16) -> u16 {
    3 * value
}

fn accepts(word: u16) -> bool {
    word <= encode(MAX_SUM) && word % 3 == 0
}

fn main() {
    let mut codebook = [false; 1 << WIDTH];
    for value in 0..=MAX_SUM {
        codebook[usize::from(encode(value))] = true;
    }
    for word in 0..(1 << WIDTH) {
        assert_eq!(accepts(word), codebook[usize::from(word)]);
    }

    let (mut clean, mut singles, mut doubles, mut undetected) = (0, 0, 0, 0);
    for left in 0..64 {
        for right in 0..64 {
            let word = encode(left) + encode(right);
            assert_eq!(word, encode(left + right));
            assert!(accepts(word));
            clean += 1;
            for i in 0..WIDTH {
                assert!(!accepts(word ^ (1 << i)));
                singles += 1;
                for j in (i + 1)..WIDTH {
                    doubles += 1;
                    if accepts(word ^ (1 << i) ^ (1 << j)) {
                        undetected += 1;
                    }
                }
            }
        }
    }
    assert!(undetected > 0);
    println!("clean={clean} single_detected={singles} double_checked={doubles} double_undetected={undetected}");
}

//
// Rust で素数を100個生成するサンプル
//

// 素数判定をする関数
// この関数は、nで与えられた整数を2～n自身の一つ前までの数で割ることで、
// 素数かどうかを判定するという素朴なもの
fn is_prime(n: usize) -> bool {
    for i in 2..n {
        if n % i == 0 {
            return false;
        }
    }
    return true;
}

// 素数を100個求める関数
fn get_primes(primes: &mut[usize; 100]) {
    let mut i = 2;
    let mut count = 0;
    //
    // count が100に達するまで繰り返す
    while count < 100 {
        if is_prime(i) {
            primes[count] = i;
            count += 1;
        }
        i += 1;
    }
}

fn main() {
    // 初期値0の配列を100個用意する
    // この配列の初期化はRust特有のもので、[0; 100] と書くことでint型の0が100個入った配列という意味になる
    // C言語で書くなら、int primes[100] = {0}; という形
    let mut primes = [0; 100];

    // 素数を100個求める
    get_primes(&mut primes);

    // 結果を表示
    println!("{:?}", primes);
}

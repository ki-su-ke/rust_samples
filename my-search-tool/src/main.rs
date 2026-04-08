use walkdir::WalkDir;
use std::env;

//
// WalkDirを使って、指定されたディレクトリ以下のファイルを再帰的に探索する
// 探索対象はコマンドライン引数で与える
//
// 実行してみたら確かにめっちゃ早い
// というわけで、実行時コマンドラインの例
// Rustでは、'--'の後にコマンドライン引数をセットする
// ex.) cargo run -- G:\Gemini_cli\workspace\rust_samples\my-search-tool
// 3x2.) cargo run -- .  これで現在のディレクトリ以下を走査となる

fn main() {
    // コマンドライン引数の取得（イテレータとして扱える） ここでパスを取得する
    let target_dir = env::args().nth(1).unwrap_or_else(|| ".".to_string());
    // env::args()はプログラム実行時の引数を返すイテレータで：
    // nth(0) = プログラム名
    // nth(1) = 最初の引数
    // nth(2) = 2番目の引数...
    // なのでcargo run -- target_directoryのように実行すると、
    // target_directoryがtarget_dirに設定される

    println!("Searching in: {}", target_dir);

    // 高速な再帰走査
    for entry in WalkDir::new(target_dir)
        .follow_links(false) // シンボリックリンクをたどらない
        .into_iter() // イテレータに変換
        .filter_map(|e| e.ok()) // エラー(権限なし等)を安全にスキップ
    {
        // 各entryを処理
        let path = entry.path();
        if path.is_file() {
            // 安全な文字列置換(RustはUTF-8を厳格に扱う)
            println!("{}", path.display());
        }
    }
}
/*
注目してほしいポイント
.filter_map(|e| e.ok()): C++なら try-catch や戻り値チェックが並ぶところを、関数型プログラミングのスタイルで「正常系だけ」を綺麗に抽出できます。
path.display(): Rustの String は厳格にUTF-8ですが、OSのパスはそうとは限りません。その「不確実性」をどう言語が扱っているかが垣間見えます。
コンパイル速度: C++に比べると少し遅く感じるかもしれませんが、その分、通った後の安心感（実行時エラーの少なさ）は格別です。
これをベースに、「ファイルの中身を grep する機能」を追加したくなったタイミングで、Rust最強の並列化ライブラリ rayon を導入すると、マルチスレッドの安全性が確信に変わります。
*/
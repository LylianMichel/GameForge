fn main() {
    assert_eq!(std::env::args_os().count(), 1);
    std::fs::write("lancement-reussi.txt", "fixture locale").expect("write fixture marker");
}

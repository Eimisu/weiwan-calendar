fn main() {
    if let Err(error) = weiwan_calendar::run() {
        eprintln!("未完日历启动失败：{error}");
    }
}

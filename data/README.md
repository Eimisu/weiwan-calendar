# 节日数据

## 中国传统节日

`traditional-dates.bin` 是从香港天文台公历与农历日期对照表派生的日期表，范围为 1901—2100 年。200 年共 4,000 字节，无需运行时农历依赖。

数据按公历年份排列，每年十个小端序 `u16`，值为该年从 1 开始的年内序号。顺序为腊八、除夕、春节、元宵、清明、端午、七夕、中秋、重阳、第二次腊八。0 表示该年没有对应日期。部分公历年有两次腊八，因此保留第十项。闰月不重复标注民俗节日。清明取天文台的北京时间日期。

数据源为香港天文台的 [公历与农历日期对照表](https://www.hko.gov.hk/tc/gts/time/conversion.htm)，原始文件示例为 [2026 年](https://www.hko.gov.hk/tc/gts/time/calendar/text/files/T2026c.txt)。远期农历日期有预测边界，须以日后官方历书为准。

重新生成时运行以下命令。原始文本缓存仅留在 `.local/holiday-sources/`，不随应用分发。

```sh
/usr/bin/python3 tools/update-traditional-dates.py
```

## 中国传统节日的休班安排

仅录入春节、清明、端午、中秋对应的官方放假及补班，内置已核对的 2025、2026、2027 年通知。其他年份后台通过中国政府网检索正式通知并静默缓存，不自动推测。常规周末不标“休”，不把民俗节日一律作为放假日。

- [2025 年通知](https://www.gov.cn/zhengce/zhengceku/202411/content_6986383.htm)
- [2026 年通知](https://www.gov.cn/zhengce/zhengceku/202511/content_7047091.htm)
- [2027 年通知](https://www.gov.cn/zhengce/zhengceku/202611/content_7085102.htm)

2025 年中秋与其他假期合并，保留完整的 10 月 1—8 日及对应补班，界面称为“中秋合并假期”，不加入用户排除的节日名称。2026、2027 年其他非传统节日的假期及其调休不在本应用标注范围内。因此空白日期不代表一定上班，本应用不是完整的中国工作日计算器。单位实际休假以自身安排为准。

## 美国常见节日

包含新年、情人节、复活节、母亲节、父亲节、独立日、劳动节、万圣节、感恩节、平安夜、圣诞节。按公历日期及星期规则计算。母亲节取五月第二个星期日，父亲节取六月第三个星期日，劳动节取九月第一个星期一，感恩节取十一月第四个星期四。复活节使用 Gregorian Meeus/Jones/Butcher 算法。

这里是常见节日的选集，包含宗教和民俗日期。美国节日仅标实际日期，不标联邦补休日、不参与中国“休 / 班”。部分节日也在其他国家庆祝。

日期规则参考 [美国人事管理局联邦节假日说明](https://www.opm.gov/policy-data-oversight/pay-leave/federal-holidays/)、[美国海军天文台复活节日期算法](https://aa.usno.navy.mil/faq/easter)和美国法典 [36 USC §117 母亲节](https://uscode.house.gov/view.xhtml?req=granuleid:USC-prelim-title36-section117&num=0&edition=prelim)、[36 USC §109 父亲节](https://uscode.house.gov/view.xhtml?req=granuleid:USC-prelim-title36-section109&num=0&edition=prelim)。

## 更新验证

通过中国政府网自己的 `https://sousuo.www.gov.cn/search-gov/data` 检索年度通知，限制结果标题、HTTPS 来源和内容大小，实际读取对应的正式原文。应用同一年最多每 6 小时请求一次，仅下载公开的日历通知，不上传用户日程或个人信息。通知格式不符合校验时保留缓存及内置安排。

`data/tests/` 保留三年的官方通知关键正文作为解析回归样例。普通测试不联网。运行下面的独立测试可检验实际检索、下载、解析、原子缓存和离线重载。

```sh
cargo test --locked sync::tests::live_official_update_and_cache -- --ignored
```

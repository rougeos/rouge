app_title = تجربة داي
counter_value = العدد: { $count }
increment = أضف واحدًا
greeting = مرحبًا يا { $name }!
tasks_left = { $count ->
    [zero] لا مهام متبقية
    [one] مهمة واحدة متبقية
    [two] مهمتان متبقيتان
    [few] { $count } مهام متبقية
   *[other] { $count } مهمة متبقية
}
add_task = أضف

# SFTime

通过菠萝包与番茄小说网页获取小说更新时间并推送至qq群

---


## QQ机器人框架

你需要自己寻找并启动一个机器人框架, 此项目不提供相关实现

目前 **仅支持Milky协议** 

## 配置

程序首次启动会生成config.json并退出

配置文件为json格式

```json5
{
  "token": "", // 通信协议的鉴权token
  "port": 3010, // 通信协议的端口, 目前仅支持127.0.0.1
  "search_interval_secs": 300, // 每本小说查询时间间隔
  "jitter_secs": 30, // 时间间隔随机偏移, 实际查询间隔为 search_interval_secs + (0 ~ jitter_secs)
  "start_interval_secs": 60, // 订阅进程启动间隔, 此值也会受到jitter_secs影响
  "max_failed_tries": 3,  // 最大查询失败次数, 查询失败超过此值后相关订阅进程会挂起
  "suspend_duration_secs": 3600, // 订阅进程挂起时间
  "max_suspend_rounds": 3, // 允许最多挂起次数, 超过后订阅进程会直接退出
  "subscribe": [ // 订阅列表
    {
      "id": "123456789", // 书籍id, 从网页链接中获取,
      "author": "author_name", // 作者名字
      "platform": "SFACG", // 书籍平台, 从TOMATO与SFACG二选一,
      "book_name": "name", // 小说名称
      "publish_groups": [123456, 654321], // 推送的群聊id
      "notice_groups": [123456, 654321] // 当作者超过24小时没更新, 需要提醒的群聊
    }
  ] 
}
```

## 注意事项

此程序为定时查询, 因此search_interval_secs不宜设置太短, 否则可能会触发速率限制导致查询失败

start_interval_secs设置会错开每个订阅进程启动的时间, 不宜设置过短

jitter_secs会随机偏移每本书查询间隔, 以降低受到速率限制的可能性

如果你订阅的书较多, 请增加search_interval_secs的值, 以降低被速率限制的可能性

**请合理安排订阅数量、查询间隔、订阅进程启动间隔, 不要给服务器造成过大压力**

## 警告

此项目仅用于小说爱好者之间交流学习使用

禁止倒卖、商用

## 许可
```text
This work is licensed under CC BY-NC-SA 4.0. To view a copy of this license, visit https://creativecommons.org/licenses/by-nc-sa/4.0/
```


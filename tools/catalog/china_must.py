"""Official web URLs for widely used Chinese services that must stay in the catalog.

Curated ChatNest rows already cover many of these; the builder only adds a
row when the host is not already present. Prefer official web apps over
marketing homepages when both exist.
"""

# id|name|nameZh|url|group|keywords|iconHost
CHINA_MUST = r"""
wechat|WeChat|微信网页版|https://wx.qq.com/|messages|weixin wx 微信|weixin.qq.com
alipay|Alipay|支付宝|https://www.alipay.com/|finance|alipay zhifubao 支付宝|alipay.com
taobao|Taobao|淘宝|https://www.taobao.com/|selling|taobao 淘宝|taobao.com
tmall|Tmall|天猫|https://www.tmall.com/|selling|tmall 天猫|tmall.com
pinduoduo|Pinduoduo|拼多多|https://www.pinduoduo.com/|selling|pdd pinduoduo 拼多多 yangkeduo|pinduoduo.com
douyin|Douyin|抖音|https://www.douyin.com/|video|douyin tiktok 抖音|douyin.com
weibo|Weibo|微博|https://weibo.com/|social|weibo 微博 sina|weibo.com
bilibili|Bilibili|哔哩哔哩|https://www.bilibili.com/|video|bilibili b站 哔哩|bilibili.com
netease|NetEase|网易|https://www.163.com/|news|netease 163 网易|163.com
huawei|Huawei|华为|https://www.huawei.com/|life|huawei 华为|huawei.com
xiaomi|Xiaomi|小米|https://www.mi.com/|life|xiaomi mi 小米|mi.com
jd|JD|京东|https://www.jd.com/|selling|jd jingdong 京东|jd.com
baidu|Baidu|百度|https://www.baidu.com/|search|baidu 百度|baidu.com
qq|QQ|QQ|https://im.qq.com/|messages|qq tencent 腾讯|im.qq.com
china-mobile|China Mobile|中国移动|https://www.10086.cn/|life|10086 移动|10086.cn
china-unicom|China Unicom|中国联通|https://www.10010.com/|life|10010 联通|10010.com
china-telecom|China Telecom|中国电信|https://www.189.cn/|life|189 电信|189.cn
gov-cn|China Government|中国政府网|https://www.gov.cn/|life|gov 政府 政务|gov.cn
12306|12306|铁路12306|https://www.12306.cn/|travel|12306 铁路 火车票|12306.cn
icbc|ICBC|工商银行|https://www.icbc.com.cn/|finance|icbc 工商银行|icbc.com.cn
ccb|CCB|建设银行|https://www.ccb.com/|finance|ccb 建设银行|ccb.com
abc|ABC|农业银行|https://www.abchina.com/|finance|abc 农业银行|abchina.com
boc|Bank of China|中国银行|https://www.boc.cn/|finance|boc 中国银行|boc.cn
cmb|CMB|招商银行|https://www.cmbchina.com/|finance|cmb 招商银行|cmbchina.com
zhihu|Zhihu|知乎|https://www.zhihu.com/|social|zhihu 知乎|zhihu.com
douban|Douban|豆瓣|https://www.douban.com/|social|douban 豆瓣|douban.com
xiaohongshu|Xiaohongshu|小红书|https://www.xiaohongshu.com/|social|xhs red 小红书|xiaohongshu.com
kuaishou|Kuaishou|快手|https://www.kuaishou.com/|video|kuaishou 快手|kuaishou.com
youku|Youku|优酷|https://www.youku.com/|video|youku 优酷|youku.com
iqiyi|iQIYI|爱奇艺|https://www.iqiyi.com/|video|iqiyi 爱奇艺|iqiyi.com
tencent-video|Tencent Video|腾讯视频|https://v.qq.com/|video|tencent video 腾讯视频|v.qq.com
netease-music|NetEase Music|网易云音乐|https://music.163.com/|music|163 music 网易云|music.163.com
qq-music|QQ Music|QQ音乐|https://y.qq.com/|music|qq music QQ音乐|y.qq.com
feishu|Feishu|飞书|https://www.feishu.cn/|work|feishu lark 飞书|feishu.cn
dingtalk|DingTalk|钉钉|https://www.dingtalk.com/|work|dingtalk 钉钉|dingtalk.com
wecom|WeCom|企业微信|https://work.weixin.qq.com/|work|wecom 企业微信|work.weixin.qq.com
aliyun|Alibaba Cloud|阿里云|https://www.aliyun.com/|cloud|aliyun 阿里云|aliyun.com
huaweicloud|Huawei Cloud|华为云|https://www.huaweicloud.com/|cloud|huaweicloud 华为云|huaweicloud.com
baidu-pan|Baidu Netdisk|百度网盘|https://pan.baidu.com/|cloud|baidu pan 百度网盘|pan.baidu.com
aliyundrive|Aliyun Drive|阿里云盘|https://www.alipan.com/|cloud|alipan 阿里云盘|alipan.com
ctrip|Ctrip|携程|https://www.ctrip.com/|travel|ctrip 携程|ctrip.com
meituan|Meituan|美团|https://www.meituan.com/|life|meituan 美团|meituan.com
eleme|Ele.me|饿了么|https://www.ele.me/|life|eleme 饿了么|ele.me
dianping|Dianping|大众点评|https://www.dianping.com/|life|dianping 大众点评|dianping.com
csdn|CSDN|CSDN|https://www.csdn.net/|dev|csdn|csdn.net
juejin|Juejin|掘金|https://juejin.cn/|dev|juejin 掘金|juejin.cn
toutiao|Toutiao|今日头条|https://www.toutiao.com/|news|toutiao 头条|toutiao.com
thepaper|The Paper|澎湃新闻|https://www.thepaper.cn/|news|thepaper 澎湃|thepaper.cn
xinhua|Xinhua|新华网|https://www.xinhuanet.com/|news|xinhua 新华|xinhuanet.com
people|People's Daily|人民网|https://www.people.com.cn/|news|people 人民网|people.com.cn
cctv|CCTV|央视网|https://www.cctv.com/|news|cctv 央视|cctv.com
"""

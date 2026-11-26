# id | name | zh | url | color | group | awake(1/0) | quiet(1/0) | keywords | icon-domain | hint
ROWS = r"""
whatsapp|WhatsApp||https://web.whatsapp.com/|#25D366|messages|1|0|wa chat 瓦次艾普|whatsapp.com|
whatsapp-business|WhatsApp Business||https://web.whatsapp.com/|#128C7E|messages|1|0|wab business shop|business.whatsapp.com|
telegram|Telegram||https://web.telegram.org/a/|#26A5E4|messages|1|0|tg 电报 飞机|telegram.org|
telegram-k|Telegram K||https://web.telegram.org/k/|#26A5E4|messages|1|0|tg webk 电报|web.telegram.org|
messenger|Messenger||https://www.messenger.com/|#0866FF|messages|1|0|facebook fb|messenger.com|
wechat|WeChat|微信网页版|https://wx.qq.com/|#07C160|messages|1|0|weixin wx 微信|weixin.qq.com|Web WeChat only works for some accounts. 文件传输助手 is a separate tile.
wechat-filehelper|WeChat File Transfer|文件传输助手|https://filehelper.weixin.qq.com/|#07C160|messages|1|0|filehelper 文件传输 微信|filehelper.weixin.qq.com|
qq-channel|QQ Channel|QQ 频道|https://pd.qq.com/|#12B7F5|messages|1|0|qq 频道 腾讯|pd.qq.com|QQ personal chat has no web client; QQ Channel does.
discord|Discord||https://discord.com/app|#5865F2|messages|1|0|gaming|discord.com|
google-messages|Google Messages||https://messages.google.com/web/conversations|#1A73E8|messages|1|0|sms android 短信|messages.google.com|
google-voice|Google Voice||https://voice.google.com/|#34A853|messages|1|0|phone sms calls|voice.google.com|
snapchat|Snapchat||https://web.snapchat.com/|#FFFC00|messages|1|0|snap|snapchat.com|
zalo|Zalo||https://chat.zalo.me/|#0068FF|messages|1|0|vietnam|zalo.me|
line-oa|LINE Official Account|LINE 官方账号|https://chat.line.biz/|#06C755|messages|1|0|line oa business chat|line.biz|Personal LINE has no web client; this is the LINE Official Account chat.
kakao-channel|Kakao Business Chat|Kakao 频道|https://business.kakao.com/|#FEE500|messages|1|0|kakaotalk channel 카카오|business.kakao.com|Personal KakaoTalk has no web client; this is the Kakao channel console.
element|Element||https://app.element.io/|#0DBD8B|messages|1|0|matrix riot|element.io|
mattermost|Mattermost||https://community.mattermost.com/|#1E325C|messages|1|0|self hosted|mattermost.com|Self-hosted: edit the URL to your own server.
rocketchat|Rocket.Chat||https://open.rocket.chat/|#F5455C|messages|1|0|rocket self hosted|rocket.chat|Self-hosted: edit the URL to your own server.
zulip|Zulip||https://chat.zulip.org/|#6492FE|messages|1|0|self hosted|zulip.com|Self-hosted: edit the URL to your organisation.
threema|Threema Web||https://web.threema.ch/|#3FE669|messages|1|0|secure|threema.ch|
wire|Wire||https://app.wire.com/|#0667C8|messages|1|0|secure|wire.com|
chatwork|Chatwork||https://www.chatwork.com/|#F03C3C|messages|1|0|japan|chatwork.com|
line-works|LINE WORKS||https://talk.worksmobile.com/|#00C73C|messages|1|0|works mobile|line-works.com|
revolt|Revolt||https://app.revolt.chat/|#FF4655|messages|1|0|discord alternative|revolt.chat|
gitter|Gitter||https://app.gitter.im/|#ED1965|messages|1|0|matrix dev|gitter.im|
vk-messenger|VK Messenger||https://vk.com/im|#0077FF|messages|1|0|vkontakte вконтакте|vk.com|
teams-live|Teams (personal)|Teams 个人版|https://teams.live.com/v2/|#5B5FC7|messages|1|0|microsoft teams free|teams.live.com|
instagram|Instagram||https://www.instagram.com/direct/inbox/|#FF0069|social|1|0|ig dm ins|instagram.com|
facebook|Facebook||https://www.facebook.com/|#0866FF|social|0|0|fb 脸书|facebook.com|
tiktok|TikTok||https://www.tiktok.com/messages|#111111|social|0|0|抖音国际版|tiktok.com|
x|X||https://x.com/messages|#111111|social|0|0|twitter 推特|x.com|
threads|Threads||https://www.threads.com/|#111111|social|0|0|meta|threads.com|
bluesky|Bluesky||https://bsky.app/|#1185FE|social|0|0|bsky|bsky.app|
mastodon|Mastodon||https://mastodon.social/|#6364FF|social|0|0|fediverse|joinmastodon.org|Edit the URL to your own instance.
reddit|Reddit||https://www.reddit.com/chat|#FF4500|social|0|0|红迪|reddit.com|
youtube|YouTube||https://www.youtube.com/|#FF0000|social|0|0|油管 video|youtube.com|
youtube-studio|YouTube Studio||https://studio.youtube.com/|#FF0000|social|0|0|creator comments|studio.youtube.com|
pinterest|Pinterest||https://www.pinterest.com/|#E60023|social|0|0|pins|pinterest.com|
twitch|Twitch||https://www.twitch.tv/|#9146FF|social|0|0|stream live|twitch.tv|
vk|VK||https://vk.com/|#0077FF|social|0|0|vkontakte|vk.com|
tumblr|Tumblr||https://www.tumblr.com/|#001935|social|0|0|blog|tumblr.com|
weibo|Weibo|微博|https://weibo.com/|#E6162D|social|0|0|sina 新浪 微博|weibo.com|
xiaohongshu|Xiaohongshu|小红书|https://www.xiaohongshu.com/|#FF2442|social|0|0|rednote red 小红书|xiaohongshu.com|
xiaohongshu-creator|Xiaohongshu Creator|小红书创作服务|https://creator.xiaohongshu.com/|#FF2442|social|0|0|rednote creator 创作者|creator.xiaohongshu.com|
douyin|Douyin|抖音|https://www.douyin.com/|#111111|social|0|0|抖音|douyin.com|
douyin-creator|Douyin Creator|抖音创作者中心|https://creator.douyin.com/|#111111|social|0|0|抖音 创作者|creator.douyin.com|
bilibili|Bilibili|哔哩哔哩|https://www.bilibili.com/|#00AEEC|social|0|0|b站 哔哩哔哩|bilibili.com|
zhihu|Zhihu|知乎|https://www.zhihu.com/|#0066FF|social|0|0|知乎|zhihu.com|
kuaishou|Kuaishou|快手|https://www.kuaishou.com/|#FF4906|social|0|0|快手 kwai|kuaishou.com|
douban|Douban|豆瓣|https://www.douban.com/|#007722|social|0|0|豆瓣|douban.com|
linkedin|LinkedIn|领英|https://www.linkedin.com/messaging/|#0A66C2|social|0|1|in jobs 领英|linkedin.com|
meta-business|Meta Business Suite||https://business.facebook.com/latest/inbox|#0467DF|social|1|1|facebook inbox pages|business.facebook.com|
gmail|Gmail||https://mail.google.com/|#EA4335|mail|1|1|google mail inbox 谷歌邮箱|mail.google.com|
outlook|Outlook||https://outlook.live.com/mail/|#0F6CBD|mail|1|1|hotmail microsoft|outlook.live.com|
outlook-work|Outlook (work)|Outlook 工作版|https://outlook.office.com/mail/|#0F6CBD|mail|1|1|office 365 exchange|outlook.office.com|
proton-mail|Proton Mail||https://mail.proton.me/|#6D4AFF|mail|1|1|protonmail|proton.me|
icloud-mail|iCloud Mail||https://www.icloud.com/mail|#3693F3|mail|0|1|apple|icloud.com|
yahoo-mail|Yahoo Mail|雅虎邮箱|https://mail.yahoo.com/|#6001D2|mail|1|1|yahoo|mail.yahoo.com|
zoho-mail|Zoho Mail||https://mail.zoho.com/|#E42527|mail|1|1|zoho|zoho.com|
fastmail|Fastmail||https://app.fastmail.com/|#0067B9|mail|1|1|fast mail|fastmail.com|
tuta|Tuta Mail||https://app.tuta.com/|#850122|mail|1|1|tutanota|tuta.com|
gmx|GMX Mail||https://www.gmx.com/|#1C449B|mail|1|1|gmx|gmx.com|
yandex-mail|Yandex Mail||https://mail.yandex.com/|#FC3F1D|mail|1|1|яндекс почта|mail.yandex.com|
aol-mail|AOL Mail||https://mail.aol.com/|#3399FF|mail|1|1|aol|aol.com|
mailcom|mail.com||https://www.mail.com/|#004788|mail|1|1|mail.com|mail.com|
hey|HEY||https://app.hey.com/|#5522FA|mail|1|1|hey email basecamp|hey.com|
mailru|Mail.ru||https://e.mail.ru/|#005FF9|mail|1|1|mailru почта|mail.ru|
naver-mail|Naver Mail||https://mail.naver.com/|#03C75A|mail|1|1|naver 네이버|naver.com|
webde|WEB.DE||https://web.de/|#FFD800|mail|1|1|webde freemail|web.de|
posteo|Posteo||https://posteo.de/|#E1BD2B|mail|1|1|posteo|posteo.de|
mailbox-org|mailbox.org||https://login.mailbox.org/|#2DB100|mail|1|1|mailbox|mailbox.org|
superhuman|Superhuman||https://mail.superhuman.com/|#7A45E5|mail|1|1|superhuman|superhuman.com|
spike|Spike||https://app.spikenow.com/|#1E73E8|mail|1|1|spike chat mail|spikenow.com|
qq-mail|QQ Mail|QQ 邮箱|https://mail.qq.com/|#1E88E5|mail|1|1|qq 邮箱 腾讯|mail.qq.com|
exmail|Tencent Exmail|腾讯企业邮|https://exmail.qq.com/|#1E88E5|mail|1|1|腾讯企业邮箱 exmail|exmail.qq.com|
mail-163|163 Mail|163 邮箱|https://mail.163.com/|#D9001B|mail|1|1|网易 163 邮箱|mail.163.com|
mail-126|126 Mail|126 邮箱|https://mail.126.com/|#2E7D32|mail|1|1|网易 126 邮箱|mail.126.com|
netease-qiye|NetEase Qiye Mail|网易企业邮箱|https://qiye.163.com/login/|#D9001B|mail|1|1|网易 企业邮箱|qiye.163.com|
aliyun-mail|Alibaba Mail|阿里邮箱|https://qiye.aliyun.com/|#FF6A00|mail|1|1|阿里 阿里云 企业邮箱|qiye.aliyun.com|
sina-mail|Sina Mail|新浪邮箱|https://mail.sina.com.cn/|#E6162D|mail|1|1|新浪 邮箱|mail.sina.com.cn|
sohu-mail|Sohu Mail|搜狐邮箱|https://mail.sohu.com/|#FFD100|mail|1|1|搜狐 邮箱|mail.sohu.com|
teams|Microsoft Teams||https://teams.microsoft.com/v2/|#5B5FC7|work|1|1|ms teams 微软|teams.microsoft.com|
slack|Slack||https://app.slack.com/client|#4A154B|work|1|1|workspace|slack.com|
google-chat|Google Chat||https://mail.google.com/chat/|#34A853|work|1|1|gchat hangouts|chat.google.com|
feishu|Feishu|飞书|https://www.feishu.cn/messenger/|#3370FF|work|1|1|飞书 字节|feishu.cn|
lark|Lark||https://www.larksuite.com/messenger/|#3370FF|work|1|1|lark suite|larksuite.com|
dingtalk|DingTalk|钉钉|https://im.dingtalk.com/|#0089FF|work|1|1|钉钉 阿里|dingtalk.com|
wecom|WeCom (admin)|企业微信管理后台|https://work.weixin.qq.com/wework_admin/frame|#2B7CE9|work|1|1|企业微信 wecom wxwork|work.weixin.qq.com|WeCom chat itself has no web client; this is the admin console.
tencent-meeting|Tencent Meeting|腾讯会议|https://meeting.tencent.com/user-center/|#006EFF|work|0|1|腾讯会议 voov|meeting.tencent.com|
zoom|Zoom||https://app.zoom.us/wc/home|#0B5CFF|work|0|1|meeting 会议|zoom.us|
google-meet|Google Meet||https://meet.google.com/|#00897B|work|0|1|meeting hangouts|meet.google.com|
webex|Webex||https://web.webex.com/|#07C3F2|work|0|1|cisco meeting|webex.com|
notion|Notion||https://www.notion.so/|#111111|work|0|1|notes wiki 笔记|notion.so|
trello|Trello||https://trello.com/|#0C66E4|work|0|1|kanban board|trello.com|
asana|Asana||https://app.asana.com/|#F06A6A|work|0|1|tasks project|asana.com|
jira|Jira||https://home.atlassian.com/|#0C66E4|work|0|1|atlassian issues|jira.atlassian.com|Edit the URL to your-site.atlassian.net if you want to land on your board.
confluence|Confluence||https://home.atlassian.com/|#1868DB|work|0|1|atlassian wiki|confluence.atlassian.com|Edit the URL to your-site.atlassian.net/wiki.
linear|Linear||https://linear.app/|#5E6AD2|work|0|1|issues|linear.app|
clickup|ClickUp||https://app.clickup.com/|#7B68EE|work|0|1|tasks|clickup.com|
monday|monday.com||https://auth.monday.com/|#FF3D57|work|0|1|monday boards|monday.com|
airtable|Airtable||https://airtable.com/|#FCB400|work|0|1|database sheets|airtable.com|
figma|Figma||https://www.figma.com/files/|#F24E1E|work|0|1|design|figma.com|
miro|Miro||https://miro.com/app/dashboard/|#FFD02F|work|0|1|whiteboard|miro.com|
canva|Canva||https://www.canva.com/|#00C4CC|work|0|1|design|canva.com|
github|GitHub||https://github.com/notifications|#181717|work|0|1|git code|github.com|
gitlab|GitLab||https://gitlab.com/|#FC6D26|work|0|1|git code|gitlab.com|
bitbucket|Bitbucket||https://bitbucket.org/|#0052CC|work|0|1|git atlassian|bitbucket.org|
google-calendar|Google Calendar|谷歌日历|https://calendar.google.com/|#4285F4|work|0|1|calendar 日历|calendar.google.com|
google-drive|Google Drive|谷歌云端硬盘|https://drive.google.com/|#1FA463|work|0|1|drive docs files|drive.google.com|
google-docs|Google Docs||https://docs.google.com/|#4285F4|work|0|1|docs sheets slides|docs.google.com|
google-keep|Google Keep||https://keep.google.com/|#FBBC04|work|0|1|notes|keep.google.com|
m365|Microsoft 365||https://m365.cloud.microsoft/|#D83B01|work|0|1|office word excel|microsoft365.com|
onedrive|OneDrive||https://onedrive.live.com/|#0078D4|work|0|1|microsoft files|onedrive.live.com|
microsoft-todo|Microsoft To Do||https://to-do.office.com/|#2564CF|work|0|1|tasks todo|to-do.office.com|
dropbox|Dropbox||https://www.dropbox.com/home|#0061FF|work|0|1|files|dropbox.com|
box|Box||https://app.box.com/|#0061D5|work|0|1|files|box.com|
todoist|Todoist||https://app.todoist.com/|#E44332|work|0|1|tasks todo|todoist.com|
basecamp|Basecamp||https://launchpad.37signals.com/|#1D2D35|work|0|1|projects|basecamp.com|
evernote|Evernote|印象笔记|https://www.evernote.com/client/web|#00A82D|work|0|1|notes|evernote.com|
zoho-cliq|Zoho Cliq||https://cliq.zoho.com/|#0F6AE8|work|1|1|chat zoho|cliq.zoho.com|
twist|Twist||https://twist.com/|#2DA8EA|work|1|1|async chat|twist.com|
tencent-docs|Tencent Docs|腾讯文档|https://docs.qq.com/|#1E6FFF|work|0|1|腾讯文档 文档|docs.qq.com|
shimo|Shimo Docs|石墨文档|https://shimo.im/|#2F2F2F|work|0|1|石墨 文档|shimo.im|
yuque|Yuque|语雀|https://www.yuque.com/|#00B96B|work|0|1|语雀 知识库|yuque.com|
kdocs|WPS Docs|金山文档|https://www.kdocs.cn/|#2F6BFF|work|0|1|wps 金山 文档|kdocs.cn|
chatgpt|ChatGPT||https://chatgpt.com/|#412991|ai|0|1|openai gpt|chatgpt.com|
claude|Claude||https://claude.ai/|#D97757|ai|0|1|anthropic|claude.ai|
gemini|Gemini||https://gemini.google.com/|#8E75B2|ai|0|1|google bard 谷歌|gemini.google.com|
perplexity|Perplexity||https://www.perplexity.ai/|#1FB8CD|ai|0|1|search|perplexity.ai|
copilot|Microsoft Copilot||https://copilot.microsoft.com/|#4F6BED|ai|0|1|bing 微软|copilot.microsoft.com|
deepseek|DeepSeek|深度求索|https://chat.deepseek.com/|#4D6BFE|ai|0|1|deep seek 深度求索|deepseek.com|
grok|Grok||https://grok.com/|#1A1A1A|ai|0|1|xai|grok.com|
mistral|Le Chat (Mistral)||https://chat.mistral.ai/|#FA520F|ai|0|1|mistral le chat|mistral.ai|
meta-ai|Meta AI||https://www.meta.ai/|#0866FF|ai|0|1|llama meta|meta.ai|
poe|Poe||https://poe.com/|#5D5CDE|ai|0|1|quora bots|poe.com|
notebooklm|NotebookLM||https://notebooklm.google.com/|#111111|ai|0|1|google notebook|notebooklm.google.com|
ai-studio|Google AI Studio||https://aistudio.google.com/|#4285F4|ai|0|1|gemini api|aistudio.google.com|
qwen|Qwen Chat||https://chat.qwen.ai/|#615CED|ai|0|1|qwen alibaba 千问|chat.qwen.ai|
character-ai|Character.AI||https://character.ai/|#111111|ai|0|1|characters roleplay|character.ai|
pi|Pi||https://pi.ai/|#12A37F|ai|0|1|inflection|pi.ai|
manus|Manus||https://manus.im/|#111111|ai|0|1|agent|manus.im|
doubao|Doubao|豆包|https://www.doubao.com/chat/|#3C7BFF|ai|0|1|豆包 字节|doubao.com|
kimi|Kimi||https://www.kimi.com/|#111111|ai|0|1|moonshot 月之暗面 kimi|kimi.com|
tongyi|Tongyi Qianwen|通义|https://www.tongyi.com/|#615CED|ai|0|1|通义 千问 阿里|tongyi.com|
wenxin|ERNIE Bot|文心一言|https://yiyan.baidu.com/|#2932E1|ai|0|1|文心 一言 百度 ernie|yiyan.baidu.com|
zhipu|Zhipu Qingyan|智谱清言|https://chatglm.cn/|#3859FF|ai|0|1|智谱 清言 chatglm|chatglm.cn|
yuanbao|Tencent Yuanbao|腾讯元宝|https://yuanbao.tencent.com/|#2ACF85|ai|0|1|元宝 腾讯 混元|yuanbao.tencent.com|
xinghuo|iFlytek Spark|讯飞星火|https://xinghuo.xfyun.cn/desk|#1E6BFF|ai|0|1|讯飞 星火|xinghuo.xfyun.cn|
metaso|Metaso|秘塔 AI 搜索|https://metaso.cn/|#3264FF|ai|0|1|秘塔 搜索|metaso.cn|
hailuo|Hailuo AI|海螺 AI|https://hailuoai.com/|#FF5A2C|ai|0|1|海螺 minimax|hailuoai.com|
shopee|Shopee Seller|Shopee 卖家中心|https://seller.shopee.sg/|#EE4D2D|selling|1|0|shop 虾皮|shopee.sg|Seller Centre URLs differ by country. Edit the URL if this is not your region.
lazada|Lazada Seller|Lazada 卖家中心|https://sellercenter.lazada.sg/|#0F136D|selling|1|0|shop 来赞达|lazada.sg|Seller Centre URLs differ by country. Edit the URL if this is not your region.
tiktok-shop|TikTok Shop|TikTok Shop 卖家|https://seller.tiktok.com/|#111111|selling|1|0|seller|seller.tiktok.com|Shop URLs differ by country. Edit the URL if this is not your region.
temu|Temu Seller|Temu 卖家中心|https://seller.temu.com/|#FB7701|selling|1|0|shop|temu.com|
carousell|Carousell||https://www.carousell.sg/|#E23D3D|selling|1|0|marketplace|carousell.sg|The site is regional. Edit the URL if you sell somewhere else.
amazon-seller|Amazon Seller Central|亚马逊卖家中心|https://sellercentral.amazon.com/|#FF9900|selling|1|0|amazon 亚马逊|sellercentral.amazon.com|Seller Central URLs differ by marketplace.
ebay|eBay||https://www.ebay.com/mye/myebay/summary|#E53238|selling|1|0|ebay 易贝 messages|ebay.com|
etsy|Etsy||https://www.etsy.com/your/shops/me/dashboard|#F1641E|selling|1|0|etsy shop|etsy.com|
shopify|Shopify||https://admin.shopify.com/|#7AB55C|selling|1|0|shopify admin|shopify.com|
aliexpress|AliExpress Seller|速卖通卖家后台|https://csp.aliexpress.com/|#E43225|selling|1|0|aliexpress 速卖通|aliexpress.com|
alibaba|Alibaba.com Seller|阿里巴巴国际站|https://onetalk.alibaba.com/|#FF6A00|selling|1|0|alibaba 国际站|alibaba.com|
mercado-livre|Mercado Livre|美客多|https://www.mercadolivre.com.br/|#FFE600|selling|1|0|mercado libre 美客多|mercadolivre.com.br|Use mercadolibre.com.* for Spanish-speaking countries.
walmart-seller|Walmart Seller Center||https://seller.walmart.com/|#0071CE|selling|1|0|walmart 沃尔玛|seller.walmart.com|
coupang-wing|Coupang Wing||https://wing.coupang.com/|#E52528|selling|1|0|coupang 쿠팡|coupang.com|
tokopedia-seller|Tokopedia Seller||https://seller.tokopedia.com/|#03AC0E|selling|1|0|tokopedia indonesia|tokopedia.com|
qianniu|Taobao Qianniu|淘宝千牛|https://myseller.taobao.com/|#FF5000|selling|1|0|千牛 淘宝 天猫 卖家|myseller.taobao.com|
jd-seller|JD Merchant|京东商家|https://shop.jd.com/|#E1251B|selling|1|0|京东 商家 咚咚|shop.jd.com|
pdd-seller|Pinduoduo Merchant|拼多多商家后台|https://mms.pinduoduo.com/|#E02E24|selling|1|0|拼多多 商家 pdd|mms.pinduoduo.com|
doudian|Douyin Shop|抖店|https://fxg.jinritemai.com/|#111111|selling|1|0|抖店 抖音电商 飞鸽|jinritemai.com|
ali1688|1688 Workbench|1688 工作台|https://work.1688.com/|#FF6A00|selling|1|0|1688 阿里巴巴|1688.com|
xianyu|Xianyu|闲鱼|https://www.goofish.com/|#FFE60F|selling|1|0|闲鱼 二手|goofish.com|
kwaixiaodian|Kuaishou Shop|快手小店|https://s.kwaixiaodian.com/|#FF4906|selling|1|0|快手 小店|kwaixiaodian.com|
xhs-ark|Xiaohongshu Qianfan|小红书千帆|https://ark.xiaohongshu.com/|#FF2442|selling|1|0|小红书 千帆 商家|ark.xiaohongshu.com|
weixin-store|WeChat Store|微信小店|https://store.weixin.qq.com/|#07C160|selling|1|0|微信小店 视频号小店|store.weixin.qq.com|
zendesk|Zendesk||https://www.zendesk.com/login/|#03363D|selling|1|1|support helpdesk tickets 客服|zendesk.com|Edit the URL to your-company.zendesk.com.
intercom|Intercom||https://app.intercom.com/|#1F8DED|selling|1|1|support chat 客服|intercom.com|
freshdesk|Freshdesk||https://www.freshworks.com/freshdesk/login/|#25C16F|selling|1|1|support helpdesk 客服|freshdesk.com|Edit the URL to your-company.freshdesk.com.
hubspot|HubSpot||https://app.hubspot.com/|#FF7A59|selling|1|1|crm inbox|hubspot.com|
salesforce|Salesforce||https://login.salesforce.com/|#00A1E0|selling|1|1|crm|salesforce.com|
zoho-desk|Zoho Desk||https://desk.zoho.com/|#E42527|selling|1|1|support zoho 客服|desk.zoho.com|
crisp|Crisp||https://app.crisp.chat/|#1972F5|selling|1|1|live chat 客服|crisp.chat|
tidio|Tidio||https://www.tidio.com/panel/|#0566FF|selling|1|1|live chat 客服|tidio.com|
livechat|LiveChat||https://my.livechatinc.com/|#FF5100|selling|1|1|live chat 客服|livechat.com|
tawk|tawk.to||https://dashboard.tawk.to/|#03A84E|selling|1|1|live chat 客服|tawk.to|
helpscout|Help Scout||https://secure.helpscout.net/|#1292EE|selling|1|1|support mail 客服|helpscout.com|
front|Front||https://app.frontapp.com/|#A857F1|selling|1|1|shared inbox|front.com|
chatwoot|Chatwoot||https://app.chatwoot.com/|#1F93FF|selling|1|1|support open source 客服|chatwoot.com|
respond-io|respond.io||https://app.respond.io/|#0B6BFF|selling|1|1|omnichannel whatsapp 客服|respond.io|
manychat|ManyChat||https://app.manychat.com/|#0084FF|selling|1|1|instagram messenger automation|manychat.com|
meiqia|Meiqia|美洽|https://app.meiqia.com/|#1E8CFF|selling|1|1|美洽 客服|meiqia.com|
deepl|DeepL||https://www.deepl.com/translator|#0F2B46|other|0|1|translate 翻译|deepl.com|
google-translate|Google Translate|谷歌翻译|https://translate.google.com/|#4285F4|other|0|1|translate 翻译|translate.google.com|
spotify|Spotify||https://open.spotify.com/|#1DB954|other|0|1|music 音乐|spotify.com|
youtube-music|YouTube Music||https://music.youtube.com/|#FF0000|other|0|1|music 音乐|music.youtube.com|
feedly|Feedly||https://feedly.com/|#2BB24C|other|0|1|rss news|feedly.com|
"""

SKIPPED = [
    ("Signal", "No official web client (desktop and phone only)."),
    ("QQ (personal chat)", "Tencent closed WebQQ in 2019; QQ Channel and QQ Mail are included instead."),
    ("LINE (personal chat)", "Only desktop, phone and a Chrome extension; LINE Official Account chat is included."),
    ("KakaoTalk (personal)", "No web client; the Kakao Business console is included."),
    ("Viber", "No web client (desktop and phone only)."),
    ("Skype", "Microsoft retired Skype in May 2025; use Teams (personal)."),
    ("WeCom chat (企业微信聊天)", "No web chat client; the WeCom admin console is included."),
    ("iMessage", "Apple has no web client."),
    ("ICQ", "Service shut down in June 2024."),
    ("Kik", "Phone only."),
    ("Session / SimpleX / Briar", "No web clients by design."),
]

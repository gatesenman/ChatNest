"""Standard catalog groups and a domain/keyword classifier."""

from urllib.parse import urlparse

GROUPS = [
    "messages", "mail", "work", "social", "ai", "selling",
    "video", "music", "news", "cloud", "dev", "design",
    "finance", "education", "travel", "game", "life",
    "search", "tools", "other",
]

# Keyword → group, applied to domain labels + title + existing keywords (lowercase).
# First match in this ordered list wins, so put more specific groups first.
KEYWORD_RULES = [
    ("messages", "whatsapp telegram messenger wechat weixin discord slack teams chatwork "
                 "line zalo kakao element mattermost rocketchat zulip revolt threema wire "
                 "imessage signal viber skype chat messenger dingding 钉钉 企业微信 lark feishu "
                 "workplace intercom crisp tawk zendesk-chat google-messages"),
    ("mail", "gmail outlook hotmail protonmail proton.me fastmail tutanota tuta zoho-mail "
             "yahoo-mail icloud-mail mail. qq-mail 163-mail 126 mail.ru gmx web.de "
             "exmail mailbox posteo hey.com superhuman spike roundcube thunderbird "
             "yandex-mail aol-mail naver-mail 邮箱 邮件 email mail"),
    ("ai", "openai chatgpt claude anthropic gemini copilot grok xai deepseek tongyi qwen "
           "kimi moonshot zhipu chatglm baichuan doubao midjourney runway stability "
           "huggingface perplexity poe character.ai nvidia-nim suno udio iflytek xinghuo "
           "sparkdesk 通义 文心 讯飞 星火 智谱 月之暗面 langchain cursor groq together.ai "
           "replicate fal.ai leonardo playgroundai jasper copy.ai writesonic notion-ai"),
    ("finance", "paypal stripe square alipay wechatpay tenpay unionpay visa mastercard "
                "amex bank paypal wise revolut monzo n26 chase wellsfargo bankofamerica "
                "hsbc citibank barclays capitalone fidelity vanguard schwab etrade "
                "coinbase binance kraken okx bybit kucoin huobi gate.io bitfinex "
                "robinhood etoro tradingview bloomberg-market morningstar "
                "paypal venmo cashapp zelle alipay 支付宝 微信支付 招行 工行 建行 农行 中行 "
                "icbc ccb abc cmb bankcomm spdb citic paypal tax irs zerodha groww "
                "payoneer worldpay adyen checkout.com already 证券 理财 银行 支付 stock broker "
                "forex coin crypto wallet metamask phantom uniswap"),
    ("selling", "amazon shopify ebay etsy aliexpress taobao tmall 1688 jd pinduoduo pdd "
                "shopee lazada merckari rakuten walmart target costco instacart "
                "shop mercari poshmark depop alibaba seller central woocommerce "
                "magento bigcommerce squarespace-shop 淘宝 天猫 京东 拼多多 闲鱼 抖音电商 "
                "shopify-admin stripe-dashboard square-dashboard 客服 kuaishou-shop"),
    ("video", "youtube netflix twitch hulu disneyplus disney+ primevideo max hbo "
              "iqiyi youku tencent-video mango-tv bilibili vimeo dailymotion "
              "tiktok-studio vlive niconico crunchyroll funimation plex jellyfin "
              "emby kodi peacock paramountplus appletv tubi Pluto 爱奇艺 优酷 腾讯视频 "
              "芒果 哔哩 西瓜 视频 直播 youtube-studio rumble odysee"),
    ("music", "spotify apple-music youtube-music amazon-music tidal deezer soundcloud "
              "pandora qqmusic netease-music 网易云 qq音乐 酷狗 酷我 虾米 bandcamp "
              "audiomack mixcloud anghami jiosaavn gaana boomplay palcomp3 "
              "podcast pocket-casts overcast anchor.fm ximalaya 喜马拉雅 music 音乐"),
    ("cloud", "dropbox google-drive onedrive box.com mega.nz pcloud icloud "
              "baidu-pan 百度网盘 aliyundrive 阿里云盘 nutstore jianguoyun wetransfer "
              "mediafire mega sync.com testdisk nextcloud owncloud filen internxt "
              "drive 网盘 storage s3-console wasabi backblaze"),
    ("design", "figma canva adobe photoshop illustrator lightroom xd premiere "
              "sketch invision dribbble behance notion-design miro mural "
              "lottie framer webflow princples zeplin abstract.design "
              "photopea pixlr remove.bg midjourney-design 设计 稿定 创客贴"),
    ("dev", "github gitlab bitbucket sourceforge stackoverflow stack-exchange "
            "npmjs pypi docker hub.docker digitalocean linode vultr heroku "
            "vercel netlify cloudflare-pages render fly.io railway.app "
            "aws-console azure-portal console.cloud.google "
            "jira atlassian confluence bitbucket sourcetree "
            "postman insomnia swagger openai-platform "
            "kubernetes terraform ansible jenkins circleci travis-ci "
            "sentry datadog newrelic grafana prometheus "
            "leetcode hackerrank codeforces atcoder "
            "mdn w3schools dev.to hashnode npm yarn pnpm "
            "android-studio visualstudio codesandbox codepen replit glitch "
            "cursor.sh copilot-dev 开发 开源"),
    ("education", "coursera udemy udacity edx khanacademy duolingo memrise "
                  "skillshare brilliant masterclass linkedin-learning "
                  "wikipedia wiktionary britannica quizlet anki "
                  "classroom.google moodle canvas blackboard "
                  "清华 学堂在线 中国大学mooc 网易云课堂 腾讯课堂 作业帮 猿辅导 "
                  "zhihu-edu 学习 教育 school university 慕课"),
    ("travel", "booking airbnb expedia agoda tripadvisor hotels.com kayak "
               "skyscanner ctrip trip.com 携程 去哪儿 qunar 飞猪 fliggy 马蜂窝 "
               "12306 rails 铁路 amtrak united delta american-airlines "
               "southwest ryanair easyjet emirates qatarLufthansa "
               "uber lyft grab didi 滴滴 maps google-maps amap 高德 百度地图 "
               "waze apple-maps openstreetmap airline hotel 旅行 机票 酒店"),
    ("game", "steam epicgames origin ubisoft battle.net playstation xbox "
             "nintendo roblox minecraft riot leagueoflegends valorant "
             "mihoyo hoyoverse genshin 原神 崩坏 米哈游 "
             "discord-game twitch-game ea.com rockstargames "
             "chess.com lichessygamesitch.io crazygames miniclip "
             "网易游戏 腾讯游戏 游戏 game"),
    ("work", "notion asana monday trello clickup jira confluence linear height "
             "airtable coda slack-work teams-work feishu lark dingding wecom "
             "google-docs google-sheets google-slides office microsoft365 "
             "word excel powerpoint onenote sharepoint "
             "zoom webex meet google-meet tencent-meeting 腾讯会议 "
             "dropbox-paper evernote onenote obsidian "
             "salesforce hubspot zendesk freshdesk intercom "
             "servicenow workday bamboohr gusto adp "
             "quickbooks xero freshbooks wave "
             "webex gotomeeting cal.com calendly dingtalk "
             "金山文档 腾讯文档 石墨 飞书 钉钉 企业微信 办公 协作 docs sheets"),
    ("social", "facebook instagram twitter x.com threads tiktok snapchat "
               "linkedin reddit tumblr pinterest vk ok.ru weibo 微博 "
               "xiaohongshu 小红书 douyin 抖音 kuaishou 快手 zhihu 知乎 "
               "douban 豆瓣 tieba 贴吧 mastodon bluesky bereal clubhouse "
               "youtube-community 小红书 社交 social"),
    ("news", "nytimes washingtonpost wsj ft.com economist reuters apnews "
             "bbc cnn foxnews msnbc npr guardian independent telegraph "
             "caixin 财新 新华 人民网 央视 news.qq 腾讯新闻 网易新闻 新浪新闻 "
             "toutiao 今日头条 thepaper 澎湃 zaobao 联合早报 "
             "wikipedia-news medium substack typora 新闻 资讯 news"),
    ("life", "instagram-shop craigslist thumbtack angi yelp tripadvisor-life "
             "weather weather.com accuweather 天气 美团 meituan eleme 饿了么 "
             "dianping 大众点评 58.com anjuke lianjia 链家 zillow redfin "
             "indeed glassdoor 智联 前程无忧 BOSS直聘 liepin "
             "taobao-life jd-life health webmd mayoclinic 丁香医生 haodf "
             "reddit-life quora stackexchange "
             "ikea home depot lowes 生活 本地 外卖"),
]

# High-confidence domain → group (overrides keywords). Lowercased registrable domain.
DOMAIN_GROUP = {
    "web.whatsapp.com": "messages", "whatsapp.com": "messages",
    "telegram.org": "messages", "web.telegram.org": "messages",
    "messenger.com": "messages", "discord.com": "messages", "discord.gg": "messages",
    "slack.com": "work", "teams.microsoft.com": "work", "teams.live.com": "messages",
    "mail.google.com": "mail", "gmail.com": "mail", "outlook.live.com": "mail",
    "outlook.office.com": "mail", "outlook.com": "mail", "proton.me": "mail",
    "google.com": "other",  # search
    "bing.com": "other", "duckduckgo.com": "other", "baidu.com": "other",
    "youtube.com": "video", "youtu.be": "video", "netflix.com": "video",
    "facebook.com": "social", "instagram.com": "social", "twitter.com": "social",
    "x.com": "social", "tiktok.com": "social", "linkedin.com": "social",
    "reddit.com": "social", "weibo.com": "social", "zhihu.com": "social",
    "amazon.com": "selling", "amazon.co.uk": "selling", "amazon.de": "selling",
    "amazon.co.jp": "selling", "taobao.com": "selling", "tmall.com": "selling",
    "jd.com": "selling", "ebay.com": "selling", "shopify.com": "selling",
    "github.com": "dev", "gitlab.com": "dev", "stackoverflow.com": "dev",
    "openai.com": "ai", "chatgpt.com": "ai", "anthropic.com": "ai", "claude.ai": "ai",
    "spotify.com": "music", "soundcloud.com": "music",
    "dropbox.com": "cloud", "box.com": "cloud",
    "figma.com": "design", "canva.com": "design", "adobe.com": "design",
    "notion.so": "work", "notion.com": "work", "atlassian.com": "work",
    "salesforce.com": "work", "zoom.us": "work", "zoom.com": "work",
    "paypal.com": "finance", "stripe.com": "finance", "alipay.com": "finance",
    "binance.com": "finance", "coinbase.com": "finance",
    "booking.com": "travel", "airbnb.com": "travel", "tripadvisor.com": "travel",
    "uber.com": "travel", "lyft.com": "travel",
    "steamcommunity.com": "game", "steampowered.com": "game", "epicgames.com": "game",
    "nytimes.com": "news", "bbc.com": "news", "bbc.co.uk": "news", "cnn.com": "news",
    "wikipedia.org": "education", "wikimedia.org": "education",
    "coursera.org": "education", "udemy.com": "education",
    "meituan.com": "life", "dianping.com": "life",
    "apple.com": "tools", "microsoft.com": "tools", "office.com": "work",
    "google.com": "search", "google.cn": "search", "google.de": "search",
    "google.fr": "search", "google.co.uk": "search", "google.co.jp": "search",
    "google.com.hk": "search", "google.com.br": "search", "google.com.tw": "search",
    "google.com.au": "search", "google.co.kr": "search", "google.ca": "search",
    "google.ru": "search", "bing.com": "search", "baidu.com": "search",
    "baidu.cn": "search", "duckduckgo.com": "search", "yahoo.com": "search",
    "yahoo.co.jp": "search", "yandex.ru": "search", "yandex.com": "search",
    "ecosia.org": "search", "qwant.com": "search", "startpage.com": "search",
    "sogou.com": "search", "so.com": "search", "360.cn": "search",
    "translate.google.com": "tools", "mozilla.org": "tools", "firefox.com": "tools",
    "opera.com": "tools", "brave.com": "tools", "vivaldi.com": "tools",
    "windows.com": "tools", "samsung.com": "tools", "samsung.com.cn": "tools",
    "huawei.com": "tools", "xiaomi.com": "tools", "ibm.com": "tools",
    "oracle.com": "tools", "intuit.com": "finance", "qq.com": "messages",
    "azure.com": "cloud", "cloud.microsoft": "cloud", "oraclecloud.com": "cloud",
    "yandexcloud.net": "cloud", "ovhcloud.com": "cloud", "myhuaweicloud.com": "cloud",
    "hicloud.com": "cloud", "samsungcloud.com": "cloud", "wordpress.org": "dev",
    "wordpress.com": "work", "blogspot.com": "social", "msn.com": "news",
    "dzen.ru": "news", "amazonvideo.com": "video", "amazonalexa.com": "life",
    "nginx.org": "dev", "nginx.com": "dev", "apache.org": "dev", "f5.com": "dev",
    "workers.dev": "dev", "tencent.com": "life", "meta.com": "social",
    "metacritic.com": "news", "europa.eu": "news", "nih.gov": "education",
    "cloudflare.com": "dev", "gandi.net": "tools", "ui.com": "tools",
    "google.dev": "dev", "google.org": "education",

    "live.com": "mail", "microsoftonline.com": "work",
    "icloud.com": "cloud", "office365.com": "work",
}


def domain_of(url_or_host: str) -> str:
    text = url_or_host.strip().lower()
    if "://" in text:
        try:
            text = urlparse(text).hostname or text
        except Exception:
            pass
    text = text.split("/")[0].split(":")[0]
    if text.startswith("www."):
        text = text[4:]
    return text


def tokens(text: str) -> set[str]:
    import re
    text = (text or "").lower()
    text = text.replace(".", " ").replace("-", " ").replace("_", " ").replace("/", " ")
    return {t for t in re.split(r"[^a-z0-9\u4e00-\u9fff]+", text) if t}


def classify(domain: str, title: str = "", keywords: str = "", preset: str | None = None) -> str:
    if preset and preset in GROUPS:
        return preset
    d = domain_of(domain)
    if d in DOMAIN_GROUP:
        return DOMAIN_GROUP[d]
    # strip leading www already; try registrable
    parts = d.split(".")
    if len(parts) > 2:
        apex = ".".join(parts[-2:]) if parts[-1] not in {"uk", "jp", "au", "br", "cn", "hk", "tw"} else ".".join(parts[-3:]) if len(parts) >= 3 else d
        # cn.com etc.
        if parts[-1] in {"uk", "jp", "au", "br", "hk", "tw"} and len(parts) >= 2 and parts[-2] in {"co", "com", "or", "ne", "ac", "org", "net", "gov"}:
            apex = ".".join(parts[-3:]) if len(parts) >= 3 else d
        elif parts[-1] == "cn" and len(parts) >= 2 and parts[-2] in {"com", "net", "org", "gov", "edu"}:
            apex = ".".join(parts[-3:]) if len(parts) >= 3 else d
        else:
            apex = ".".join(parts[-2:])
        if apex in DOMAIN_GROUP:
            return DOMAIN_GROUP[apex]
    hay_tokens = tokens(f"{d} {title} {keywords}")
    # Also each dotted label of the domain.
    hay_tokens |= tokens(d.replace(".", " "))
    for group, words in KEYWORD_RULES:
        for word in words.split():
            word = word.strip().lower()
            if len(word) < 3:
                continue
            # Chinese words: substring is OK.
            if any("\u4e00" <= ch <= "\u9fff" for ch in word):
                blob = f"{d} {title} {keywords}"
                if word in blob:
                    return group
                continue
            key = word.replace("-", " ")
            parts = key.split()
            if len(parts) == 1 and parts[0] in hay_tokens:
                return group
            if len(parts) > 1 and all(part in hay_tokens for part in parts):
                return group
    return classify_by_suffix(d)

def classify_by_suffix(d: str) -> str:
    labels = d.split(".")
    if not labels:
        return "other"
    if labels[-1] in {"gov"} or (len(labels) >= 2 and labels[-2] == "gov"):
        return "education"
    if labels[-1] == "edu" or (len(labels) >= 2 and labels[-2] == "edu"):
        return "education"
    if labels[-1] == "mil":
        return "education"
    # search engine country sites: google.*, bing.*, baidu.*, yandex.*, yahoo.*
    apex_name = labels[0] if labels else ""
    if len(labels) >= 2 and labels[-2] in {"co", "com", "or", "ne", "ac"} and labels[-1] in {"uk", "jp", "kr", "in", "id"}:
        apex_name = labels[-3] if len(labels) >= 3 else apex_name
    elif len(labels) >= 2:
        apex_name = labels[-2]
    if apex_name in {"google", "bing", "baidu", "yandex", "yahoo", "duckduckgo", "sogou", "ecosia", "qwant", "startpage"}:
        return "search"
    if apex_name in {"mozilla", "firefox", "opera", "brave", "vivaldi", "apple", "microsoft", "windows", "samsung", "huawei", "xiaomi", "sony", "lg", "lenovo", "dell", "hp", "asus", "acer", "ibm", "oracle", "cisco", "intel", "amd", "nvidia"}:
        return "tools"
    if apex_name in {"azure", "aws", "digitalocean", "linode", "ovh", "hetzner", "vultr", "oraclecloud", "alibabacloud", "huaweicloud", "qcloud", "myhuaweicloud"}:
        return "cloud"
    return "other"

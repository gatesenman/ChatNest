"""0.5.1 catalog classifier: host patterns + homepage title/description keywords.

Used by refine_catalog.py for rows the domain-only classifier left in "other",
and to split out the new groups (gov, bank, auto, realestate, health, sports,
shopping). Scores every group; host/title hits count double.
"""
from __future__ import annotations

import re

NEW_GROUPS = ["gov", "bank", "shopping", "auto", "realestate", "health", "sports", "tech", "business"]

# group -> keywords (lowercase; CJK matched as substrings, latin as word prefixes)
KW: dict[str, str] = {
    "gov": "государственн госуслуги правительство министерство 政府 官公庁 دولت وزارت gobierno gouvernement regierung rząd hükümet 정부 meteorological meteorology weather-service institute-of national- government ministry ministerio ministère ministero ministerium gouvernement gobierno governo "
           "regierung parliament senate congress municipality municipal city-of county council embassy "
           "consulate police court justice tribunal customs immigration visa-application tax-office "
           "public-service federal state-of agency authority commission 政府 人民政府 政务 公安 法院 检察 "
           "税务 海关 人社 社保 公积金 医保 民政 教育局 卫健委 市场监管 国务院 部委 政务服务 12345 "
           "行政 官方网站-政府 gov 政府网 公共服务 statistics census electoral election postal post-office "
           "correios poste 邮政 政府門戶 行政院 市政府 省政府 区政府 县政府 委员会",
    "bank": "bank banking banco banque bancaire sparkasse volksbank credit-union insurance insurer "
            "assurance seguros versicherung mortgage loan loans 银行 保险 信用卡 储蓄 人寿 财险 农信 "
            "农商 信用社 网银 证券 基金 期货 信托 理财 投资 brokerage securities fund invest investing "
            "credit-card visa mastercard 银联 stock-exchange exchange-rate",
    "shopping": "купить магазин интернет-магазин 通販 ショップ ショッピング خرید فروشگاه compra comprar ofertas oferta loja tienda einkaufen angebote achat soldes 割引 セール sklep zakupy alışveriş indirim mağaza toko belanja 쇼핑몰 promo promotions mall shop shopping store tienda loja boutique outlet deals coupon coupons discount sale "
                "buy online-shop online-store marketplace retail retailer fashion clothing apparel shoes "
                "furniture electronics-store grocery supermarket 商城 购物 网购 旗舰店 优惠 折扣 特价 服装 "
                "女装 男装 鞋 家具 家电 超市 团购 秒杀 официальный-магазин магазин einkaufen kaufen "
                "ショッピング 通販 쇼핑 cart checkout",
    "auto": "خودرو авто автомобил 車 coche carro voiture fahrzeug samochód araba mobil 자동차 car cars auto autos automotive automobile vehicle vehicles motor motors motorcycle dealer "
            "dealership used-cars carsales tyre tire truck ev electric-vehicle 汽车 车 二手车 4s 汽车之家 "
            "懂车帝 易车 新能源车 驾考 voiture coche carro fahrzeug 自動車 자동차",
    "realestate": "real-estate realestate realty realtor property properties apartment apartments rent "
                  "rental homes housing house-for-sale mortgage-rates 房产 房地产 楼盘 二手房 租房 新房 "
                  "物业 家居装修 装修 inmobiliaria imobiliária immobilien immobilier 不動産 부동산",
    "health": "анализы медицин лаборатор клиника врач 医療 病院 クリニック médecin médical saúde salud gesundheit arzt apotheke farmacia pharmacie پزشک سلامت درمان 의료 hospitals laboratory health healthcare hospital clinic medical medicine doctor doctors pharmacy pharma drug "
              "drugs dental dentist nurse patient patients wellness fitness nutrition diet mental-health "
              "医院 医疗 健康 医生 药 药房 诊所 挂号 体检 养生 中医 口腔 saúde salud santé gesundheit "
              "病院 병원 covid vaccine insurance-health",
    "sports": "sport sports football soccer basketball baseball nba nfl nhl mlb fifa uefa cricket tennis "
              "golf rugby f1 formula1 racing olympic olympics espn score scores livescore league "
              "体育 足球 篮球 赛事 比分 直播吧 运动 deportes esporte fútbol futebol fußball 스포츠 スポーツ "
              "betting-odds",
    "news": "новости газета журнал ニュース 新聞 اخبار خبر noticias notícias nachrichten actualités uutiset talousuutiset nieuws wiadomości haberler zeitung giornale quotidiano tin-tức berita 소식 小说 書籍 书城 book books kitab книга книги کتاب libros livros ebook novel novels 阅读 读书 comic-news news newspaper magazine journal times daily post herald tribune gazette press media "
            "breaking headlines report reporter editorial blog blogs article articles 新闻 资讯 日报 "
            "晚报 时报 头条 网易新闻 新浪 搜狐 凤凰 报社 杂志 noticias notícias nouvelles nachrichten "
            "новости ニュース 뉴스 berita tin-tức haber",
    "education": "univer університет университет uniwersytet üniversite hochschule univerzita università школа 大学 学校 학교 universitas dars آموزش دانشگاه курсы обучение escola 教程 学术 论文 journal-of university universidad universidade université universität college school academy "
                 "institute education learning course courses learn student students tutor exam exams "
                 "dictionary encyclopedia wiki library research scholar 大学 学院 学校 教育 课程 学习 "
                 "考试 考研 题库 网课 图书馆 百科 词典 中学 小学 幼儿 培训 留学 escuela escola école "
                 "schule 大学校 대학교 kampus",
    "travel": "отель билеты авиабилеты 航空券 ホテル بلیط هتل vuelos voos flüge hotel-booking travel trip trips hotel hotels flight flights airline airlines airport booking tour tours "
              "tourism vacation holiday cruise railway train trains bus tickets ticket map maps taxi "
              "旅游 旅行 酒店 机票 航空 机场 火车 高铁 地图 出行 打车 景区 门票 viajes viagens voyage reisen "
              "旅行 여행",
    "game": "игра игры онлайн-игра ゲーム بازی juego jogo spiel gry oyun 게임 mods mod modding game games gaming gamer play esports steam xbox playstation nintendo mmorpg rpg casino-free "
            "游戏 手游 网游 电竞 攻略 玩家 juegos jogos jeux spiele ゲーム 게임 roblox minecraft",
    "video": "кино фильм сериал anime 動画 アニメ فیلم سریال cine filme filmy dizi 영화 drama dramas 漫画 漫畫 manga webtoon 웹툰 comic comics манга donghua video videos movie movies film films tv television stream streaming watch anime series "
             "episode live-stream 影视 电影 电视剧 视频 直播 动漫 综艺 番剧 peliculas filmes películas "
             "фильмы 動画 영화",
    "music": "music song songs radio podcast podcasts lyrics album albums mp3 audio concert 音乐 歌曲 "
             "电台 播客 歌词 música musique musik 音楽 음악",
    "social": "social community forum forums bbs discuss discussion dating meet friends network "
              "社区 论坛 社交 交友 贴吧 问答 婚恋 comunidad fórum форум コミュニティ 커뮤니티",
    "finance": "золото курс-валют altın döviz 金価格 gold-price exchange-rates borsa pörssi bolsa börse валюта кредит ارز طلا bourse 股票 炒股 行情 finance financial pay payment payments wallet crypto bitcoin trading trade forex "
               "accounting invoice tax money currency 支付 钱包 财经 金融 加密 比特币 记账 发票 汇率",
    "dev": "hospedagem хостинг hosting vds vps облако облачные hébergement alojamiento domain-registration ドメイン サーバー 서버 linux vim editor terminal developer developers api sdk code coding programming github open-source opensource "
           "documentation docs devops cloud-hosting hosting server servers vps domain domains dns "
           "database 开发者 编程 代码 开源 文档 云服务器 主机 域名 运维",
    "cloud": "cloud-storage file-sharing upload download drive backup 网盘 云盘 文件分享 下载站",
    "work": "crowdsourcing クラウドソーシング 求人 仕事 вакансии работа freelance freelancer empleo trabajo emprego vagas jobboard استخدام 채용 resume cv crm erp saas project-management collaboration productivity workspace meeting meetings "
            "hr recruiting jobs job careers career hiring 招聘 求职 人才 协同 办公 项目管理 会议 "
            "empleo emploi stellenangebote vacancy vacancies",
    "ai": "ai artificial-intelligence llm gpt chatbot machine-learning 人工智能 大模型 智能体",
    "design": "design designer font fonts icon icons photo photos stock-photo image images wallpaper "
              "templates illustration 设计 素材 字体 图片 壁纸 摄影 模板",
    "tools": "tool tools converter convert generator calculator translate translator pdf download-app "
             "software app apps antivirus vpn browser extension utility utilities 工具 软件 下载 "
             "转换 翻译 计算器 浏览器 杀毒",
    "tech": "мобільн зв.язок mobile-operator tariff тариф тарифы связь мобильная 携帯 通信 运营商 移动 联通 电信 telecom telecommunications broadband fibre fiber internet-provider operator оператор mobilní tarify technology tech electronics hardware semiconductor smartphone phone phones laptop computer "
            "computers gadget gadgets 科技 数码 手机 电脑 硬件 芯片 半导体 智能硬件 家电品牌",
    "life": "recipes рецепты レシピ آشپزی receitas recetas rezepte weather погода 天気 هواشناسی horoscope гороскоп food recipe recipes restaurant restaurants delivery weather horoscope wedding pets pet "
            "baby parenting beauty cosmetics lifestyle home garden 美食 菜谱 外卖 天气 星座 婚礼 宠物 "
            "母婴 美妆 生活 家政 本地 团购 lottery 彩票 classifieds 分类信息",
    "search": "search-engine search engine 搜索 portal 门户 导航",
    "business": "company corporation corporate group inc ltd llc gmbh limited holdings industries "
                "manufacturer manufacturing solutions services enterprise b2b official-website "
                "about-us 公司 集团 有限公司 股份 企业 官网 官方网站 制造 工业 能源 电力 化工 物流 "
                "建筑 工程 consulting logistics energy industrial chemical construction engineering",
}

ADULT = re.compile(
    r"(porn|xxx|hentai|xvideos|xhamster|redtube|youporn|brazzers|chaturbate|stripchat|bongacams|livejasmin|"
    r"camsoda|onlyfans|fansly|nhentai|rule ?34|erotic|fetish|"
    r"(?<![a-z])(sex|sexy|sexo|nude|nudes|nsfw|escort|escorts|milf|jav|camgirls?|fap\w*|hookups?)(?![a-z])|"
    r"成人影|成人视频|成人小说|成人综合|成人文学|色情|情色|黄色网|小黄书|草榴|av在线|av女优|无码|里番|"
    r"エロ|アダルト|성인|سكس|نيك|紳士漫畫|绅士漫画|邪惡漫畫|邪恶漫画|本子|工口|18禁|h漫|司机社|成人|"
    r"(?<!sus)(?<!es)(?<!middle)(?<!wes)sex)", re.I)

GOV_HOST = re.compile(r"(\.gov(\.[a-z]{2})?$|\.gob\.[a-z]{2}$|\.gouv\.[a-z]{2}$|\.go\.(jp|kr|id|th|ke|tz|ug)$|"
                      r"\.gc\.ca$|\.gv\.at$|\.admin\.ch$|\.bund\.de$|\.mil(\.[a-z]{2})?$|^gov\.[a-z]{2}$|\.govt\.nz$|\.nic\.in$|"
                      r"\.gub\.uy$|\.gob$|\.gov$|\.police\.uk$|\.nhs\.uk$|\.europa\.eu$|\.un\.org$|^un\.org$)")
EDU_HOST = re.compile(r"(\.edu(\.[a-z]{2})?$|\.ac\.[a-z]{2}$|\.edu$|\.k12\.|\.sch\.[a-z]{2}$|univ|uni-[a-z]+\.de$)")

PRIORITY = ["gov", "bank", "education", "health", "auto", "realestate", "sports", "ai", "dev", "game",
            "music", "video", "travel", "news", "finance", "shopping", "design", "work", "cloud", "social",
            "tools", "tech", "life", "search", "business"]

_compiled: dict[str, list[re.Pattern]] = {}


def _patterns(group: str) -> list[re.Pattern]:
    if group not in _compiled:
        pats = []
        for kw in KW[group].split():
            kw = kw.replace("-", " ")
            if re.search(r"[\u3040-\u30ff\u3400-\u9fff\uac00-\ud7af]", kw):
                pats.append(re.compile(re.escape(kw)))
            else:
                pats.append(re.compile(r"(?<![a-z0-9])" + re.escape(kw), re.I))
        _compiled[group] = pats
    return _compiled[group]


def is_adult(host: str, text: str) -> bool:
    return bool(ADULT.search(host) or ADULT.search(text or ""))


def classify2(host: str, title: str = "", desc: str = "", kw: str = "", site: str = "") -> str | None:
    """Best group for a site, or None if nothing matches."""
    h = host.lower().removeprefix("www.")
    if GOV_HOST.search(h) or h.endswith(".gov.cn") or h == "gov.cn":
        return "gov"
    if EDU_HOST.search(h) or h.endswith(".edu.cn") or h.endswith(".ac.cn"):
        return "education"
    labels = " ".join(re.split(r"[.\-]", h.rsplit(".", 1)[0]))
    strong = f"{labels} {title} {site}".lower()
    weak = f"{desc} {kw}".lower()
    best, best_score = None, 0.0
    for group in PRIORITY:
        score = 0.0
        for pat in _patterns(group):
            if pat.search(strong):
                score += 2
            if pat.search(weak):
                score += 1
        if group == "business":
            score *= 0.6  # only when nothing more specific matches
        if score > best_score:
            best, best_score = group, score
    return best if best_score >= 1 else None


# ---- Fallback for rows whose page gave nothing usable (bot challenge, empty title) ----
CHALLENGE = re.compile(r"just a moment|attention required|access denied|security checkpoint|azure waf|"
                       r"请稍候|正在重定向|loading|403 forbidden|404 not found|503|denied boarding|"
                       r"one moment|captcha|ddos-guard|checking your browser", re.I)

HOST_HINT: list[tuple[str, re.Pattern]] = [(g, re.compile(p)) for g, p in [
    ("gov", r"polic|politie|skat\b|ministr|parliament|senat|govern|municip|council|tax\b|courts?\b"),
    ("bank", r"bank|banco|sparkasse|credit|kredit|insur|versicher|assur"),
    ("education", r"school|learn|academ|college|dnevnik|diena?ynas|study|cnki|scholar|tutor|course|campus|library|museum|museo"),
    ("health", r"health|medic|clinic|pharm|hospital|doctor|genentech|^gene\b|dental"),
    ("auto", r"auto|motor|\bcars?\b|gmc\b|vehicle|tyre|tire|michelin"),
    ("realestate", r"estate|immo|realt|nieruchom|adresowo|propert|housing|homes?\b|apartment"),
    ("sports", r"sport|football|soccer|\bfc\b|basket|tennis|golf|nba|nfl|cricket"),
    ("travel", r"air(line|ways)?|fly|hotel|travel|trip|\bbus|rail|tour|booking|lufthansa|choice|flysas|porter|hostel|resort|cruise"),
    ("game", r"game|casino|bet|slot|toto|satta|poker|lotto|gacor|kingdom|spin|jackpot|lego|rebrickable"),
    ("video", r"\btv\b|movie|film|drama|anime|stream|nonton|iwara|cinema|video|tube"),
    ("news", r"news|times|\bpost\b|daily|media|journal|herald|gazet|suspilne|tribune|press|magazine|science"),
    ("shopping", r"shop|store|mart|vinted|flipkart|lightinthebox|outlet|deal|market|buy|mall"),
    ("tech", r"secur|cyber|threat|soft|tech|digital|telecom|mobile|fujitsu|sharp|bosch|samsung|electr|monitor|pingdom"),
    ("dev", r"\bgit\b|\bdev\b|code|api\b|sendgrid"),
    ("cloud", r"cloud|host|server|vps|vsrv|hosting"),
    ("search", r"^ya\b|search|hitta|find|directory"),
    ("work", r"\bcrm\b|office|meet|webinar|on24|8x8|callsign|hr\b"),
    ("social", r"forum|community|chat|dating"),
    ("business", r"inc\b|corp|group|global|company|official|株式会社|公司|集团|dove\b|unilever"),
]]

CORP_TITLE = re.compile(r"株式会社|有限公司|集团|官网|官方网站|official site|corporate|\binc\b|\bltd\b|gmbh|"
                        r"\bs\.a\.|\bplc\b|holdings|group\b|company|global\b", re.I)


def classify_fallback(host: str, title: str = "", desc: str = "") -> str | None:
    """Last resort: host-label hints, then corporate-looking titles."""
    h = host.lower().removeprefix("www.")
    labels = " ".join(re.split(r"[.\-]", h.rsplit(".", 1)[0]))
    for g, pat in HOST_HINT:
        if pat.search(labels):
            return g
    text = f"{title} {desc}"
    if title and not CHALLENGE.search(title) and CORP_TITLE.search(text):
        return "business"
    return None


# ---- 0.5.1 keyword top-up (languages and verticals the first pass missed) ----
_MORE = {
    "bank": "інтернет-банк интернет-банк банк bank crédito credito kredyt pożyczk loan préstamo empréstimo 銀行",
    "news": "новини новости новина notícias noticias nachrichten nieuws wiadomości tin-tức báo haber 新聞 ニュース 뉴스 truyện reading",
    "sports": "bóng-đá bong-da futebol fútbol fussball piłka спорт футбол 足球 체육 スポーツ",
    "social": "forum foro fórum форум 论坛 討論 掲示板 커뮤니티 community cotilleo",
    "tools": "monitoring uptime proxy vpn weather tempo погода wetter clima 天气 天気 converter pdf",
    "business": "advertising adtech affiliate marketing marketer partnership platform-for-business для-бизнеса "
                "engineering consulting infrastructure agentic b2b 营销 广告 マーケティング",
    "mail": "mail2000 webmail 郵件 邮件 почта",
    "dev": "website-builder конструктор-сайтов сайт-своими-руками",
    "search": "google",
    "education": "science research university 大学 대학교 universidad università",
    "life": "cooking recipe thermometer kitchen 美食 レシピ",
    "gov": "strona-główna-miasta municipality city-of 市政府 政府",
    "cloud": "remote-access nas 远程访问",
}
for _g, _w in _MORE.items():
    KW[_g] = KW.get(_g, "") + " " + _w
_compiled.clear()

CHALLENGE = re.compile(CHALLENGE.pattern + r"|проверка браузера|需要確認|pardon our interruption|security check|"
                       r"проблема с соединением|scheduled maintenance|404|select your country|privacy policy|^features$|"
                       r"^login\b", re.I)


WD_MAP: list[tuple[str, re.Pattern]] = [(g, re.compile(p, re.I)) for g, p in [
    ("gov", r"government agency|ministry|public body|municipality|police|tax authority|national agency"),
    ("bank", r"\bbank\b|insurance|credit union"),
    ("education", r"journal|publisher|publishing|library|universit|research|academ|school|museum|encyclop|preprint|bibliographic|standards organization"),
    ("health", r"hospital|health|pharmac|medical"),
    ("news", r"newspaper|news|magazine|broadcaster|television channel|radio"),
    ("video", r"film|television series|video|streaming|anime"),
    ("music", r"music|record label|lyrics"),
    ("game", r"video game|gambling|casino|esports|lottery"),
    ("sports", r"sport|football|club"),
    ("shopping", r"online shop|e-commerce|retail|marketplace|department store|supermarket"),
    ("travel", r"airline|hotel|travel|railway|airport|transport"),
    ("auto", r"automobile|car manufacturer|vehicle"),
    ("life", r"delivery|logistics|postal|food|restaurant|weather"),
    ("social", r"forum|social network|community|dating"),
    ("work", r"freelanc|collaboration|crm|recruit|job"),
    ("search", r"web portal|search engine"),
    ("dev", r"software|programming|open-source|developer"),
    ("cloud", r"hosting|cloud|domain name registrar|data center|internet service"),
    ("tech", r"computer security|technology|electronics|telecommunication|semiconductor|internet"),
    ("business", r"company|enterprise|business|organization|nonprofit|corporation|conglomerate|manufacturer"),
]]


def classify_wd(host: str, wd_text: str) -> str | None:
    """Category from a Wikidata description / instance-of labels."""
    if not wd_text:
        return None
    for g, pat in WD_MAP:
        if pat.search(wd_text):
            return g
    return None


# 0.5.2: adult hosts that slipped through (seen among bot-challenged pages with no title).
ADULT = re.compile(ADULT.pattern + r"|missav|18comic|小黄文|黄文|simpcity|haijiao|海角社区|po18|^4hu\.|9p234|^uaa\.com|aabook|jable|"
                   r"avple|hanime|nhentai|hentai|xvideo|pornhub|onlyfans|fansly|91porn|色情|成人小说|里番|javdb|javbus|sehuatang|"
                   r"thisav|supjav|spankbang|xhamster|chaturbate|stripchat|bongacams|camsoda|erome|rule34|e-hentai|exhentai", re.I)
ADULT = re.compile(ADULT.pattern + r"|javrate|av-wiki|myavlive|japaneseasmr|comic18j|jmcomic|55comic|xsijishe|kanliao|heovl|viralkand|"
                   r"koselarab|^2468c\.|uaa0|sjs66|^mhh1\.|listcrawler|skokka|tryst\.link|spicychat|javsub|haitangsoshu|gamemale|"
                   r"meslibertines|^5xsq\.|uutupian|bakamh", re.I)
ADULT = re.compile(ADULT.pattern + r"|سکس|شهوانی|سکسی|女优|麻豆|探花|年龄确认|磁力|avhd|^av\d{2,}|luticlip|kir2kos|aish123|"
                   r"八叉书库|8xsk|18xsk|bachashuku|laowang|shahvani|madouqu|tanhua|clm10|clg88|xiongmaogb", re.I)

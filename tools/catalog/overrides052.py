"""Hand-checked display names for high-rank hosts where Wikidata / <title> give a poor card name.

OVERRIDES[host] = (English name, Chinese name, optional English descriptor, optional Chinese descriptor)
HINT_ZH: Chinese text for curated caveats (shown as tooltip and in the "added" notice, never as the card subtitle).
"""

HINT_ZH = {
    "qq-channel": "QQ 个人聊天没有网页版，此处为 QQ 频道。",
    "wechat": "网页版微信仅部分账号可用；文件传输助手为单独应用。",
    "wecom": "企业微信聊天没有网页版，此处为管理后台。",
    "tiktok-shop": "各国家/地区的店铺网址不同，如非你的站点请修改网址。",
    "amazon-seller": "卖家中心网址因站点而异。",
    "kakao-channel": "KakaoTalk 个人版没有网页版，此处为 Kakao 频道后台。",
    "zendesk": "请将网址改为 你的公司.zendesk.com。",
    "jira": "如需直接进入看板，请将网址改为 你的站点.atlassian.net。",
    "mercado-livre": "西语国家请使用 mercadolibre.com.* 站点。",
    "mastodon": "请将网址改为你所在的实例。",
    "lazada": "卖家中心网址因国家而异，如非你的站点请修改网址。",
    "shopee": "卖家中心网址因国家而异，如非你的站点请修改网址。",
    "freshdesk": "请将网址改为 你的公司.freshdesk.com。",
    "mattermost": "自托管服务：请将网址改为你的服务器。",
    "line-oa": "LINE 个人版没有网页版，此处为 LINE 官方账号聊天。",
    "carousell": "站点按地区区分，如在其他地区销售请修改网址。",
    "rocketchat": "自托管服务：请将网址改为你的服务器。",
    "zulip": "自托管服务：请将网址改为你的组织地址。",
}

OVERRIDES: dict[str, tuple] = {
    # Government and public bodies (acronyms keep their case)
    "nih.gov": ("NIH", "美国国立卫生研究院", "US National Institutes of Health", "美国医学研究机构"),
    "cdc.gov": ("CDC", "美国疾控中心", "US Centers for Disease Control", "美国公共卫生机构"),
    "nasa.gov": ("NASA", "美国国家航空航天局", "US space agency", "美国航天机构"),
    "fda.gov": ("FDA", "美国食品药品监督管理局", "US Food and Drug Administration", "美国药监机构"),
    "nist.gov": ("NIST", "美国国家标准与技术研究院", "US standards institute", "美国标准机构"),
    "un.org": ("UN", "联合国", "United Nations", "国际组织"),
    "miit.gov.cn": ("MIIT", "工信部", "China Ministry of Industry and IT", "中国政府部门"),
    "state.gov": ("U.S. Department of State", "美国国务院", "US foreign ministry", "美国政府部门"),
    "gov.uk": ("GOV.UK", "英国政府", "UK government services", "英国政务服务"),
    "service.gov.uk": ("GOV.UK Services", "英国政务服务", "UK government online services", "英国政务服务"),
    "gob.mx": ("Gob.mx", "墨西哥政府", "Mexico government portal", "墨西哥政务门户"),
    "gov.cn": ("Gov.cn", "中国政府网", "Chinese central government portal", "中国政府门户"),
    "who.int": ("WHO", "世界卫生组织", "World Health Organization", "国际组织"),
    "europa.eu": ("European Union", "欧盟", "EU institutions portal", "欧盟门户"),
    "irs.gov": ("IRS", "美国国税局", "US tax agency", "美国税务机构"),
    "usa.gov": ("USA.gov", "美国政府门户", "US government portal", "美国政务门户"),
    "ssa.gov": ("Social Security", "美国社会保障局", "US Social Security Administration", "美国政府机构"),
    "noaa.gov": ("NOAA", "美国国家海洋和大气管理局", "US ocean and weather agency", "美国气象机构"),
    "usgs.gov": ("USGS", "美国地质调查局", "US Geological Survey", "美国政府机构"),
    "nsf.gov": ("NSF", "美国国家科学基金会", "US National Science Foundation", "美国科研资助机构"),
    "nsfc.gov.cn": ("NSFC", "国家自然科学基金委员会", "National Natural Science Foundation of China", "中国科研资助机构"),
    "loc.gov": ("Library of Congress", "美国国会图书馆", "US national library", "美国国家图书馆"),
    "ed.gov": ("U.S. Department of Education", "美国教育部", "US education department", "美国政府部门"),
    "va.gov": ("VA", "美国退伍军人事务部", "US Veterans Affairs", "美国政府部门"),
    "census.gov": ("Census Bureau", "美国人口普查局", "US statistics agency", "美国统计机构"),
    "europarl.europa.eu": ("European Parliament", "欧洲议会", "EU parliament", "欧盟机构"),
    "chsi.com.cn": ("CHSI", "学信网", "China higher-education records", "学历查询平台"),
    "12306.cn": ("China Railway 12306", "铁路12306", "China rail tickets", "火车票购票"),
    "sgcc.com.cn": ("State Grid", "国家电网", "China power utility", "电力公司"),
    # Brands whose title or Wikidata label reads badly on a card
    "google.com": ("Google", "谷歌", "Search", "搜索引擎"),
    "apple.com": ("Apple", "苹果", "Devices and services", "苹果官网"),
    "microsoft.com": ("Microsoft", "微软", "Software and cloud", "微软官网"),
    "amazon.com": ("Amazon", "亚马逊", "Online shopping", "网上购物"),
    "wikipedia.org": ("Wikipedia", "维基百科", "Free encyclopedia", "在线百科"),
    "bosch.com": ("Bosch", "博世", "Engineering and technology", "工业科技企业"),
    "nature.com": ("Nature", "《自然》", "Scientific journal", "科学期刊"),
    "nature.org": ("The Nature Conservancy", "大自然保护协会", "Conservation nonprofit", "环保公益组织"),
}


def _load_top() -> None:
    import os
    path = os.path.join(os.path.dirname(__file__), "overrides052_top.txt")
    for line in open(path, encoding="utf-8"):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        host, en, *rest = line.split("|")
        zh = rest[0] if rest and rest[0] else en
        OVERRIDES.setdefault(host, (en, zh))


_load_top()

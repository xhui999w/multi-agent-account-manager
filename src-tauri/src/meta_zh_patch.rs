// Fork customization: lightweight, read-only Chinese UI overlay for Meta Accounts Center
// (accountscenter.meta.com / auth.meta.com). Translates both English and Japanese UI strings.
// Only modifies visible text nodes in the popup DOM; does not alter requests, cookies, or fingerprint.

pub const META_ACCOUNTS_CENTER_ZH_JS: &str = r#"
(() => {
  const host = (location.hostname || '').toLowerCase();
  if (host !== 'accountscenter.meta.com' && host !== 'auth.meta.com') return;

  if (window.__diehaoMetaZhInstalled) {
    if (typeof window.__diehaoMetaZhRescan === 'function') {
      window.__diehaoMetaZhRescan();
    }
    return;
  }
  window.__diehaoMetaZhInstalled = true;

  const EXACT = new Map([
    // ==================== English ====================
    // Brand & navigation
    ['Meta Account', 'Meta 账户'],
    ['Meta Accounts Center', 'Meta 账户中心'],
    ['Accounts Center', '账户中心'],
    ['Account Center', '账户中心'],
    ['Home', '首页'],
    ['Profiles', '主页'],
    ['Accounts', '账户'],
    ['Settings', '设置'],
    ['Account settings', '账户设置'],
    ['Login and security', '登录与安全'],
    ['Password and security', '密码与安全'],
    ['Personal details', '个人详情'],
    ['Your information and permissions', '你的信息与权限'],
    ['Ad preferences', '广告偏好'],
    ['Connected experiences', '互联体验'],
    ['Meta Pay', 'Meta 支付'],
    ['Manage account', '管理账户'],
    ['Manage accounts', '管理账户'],
    ['Manage', '管理'],
    ['Notifications', '通知'],
    ['Privacy', '隐私'],
    ['Language', '语言'],
    ['Help', '帮助'],
    ['Help Center', '帮助中心'],

    // Home screen & banner
    ['Control how your account works across Meta apps and devices.', '管理你的账户在各个 Meta 应用和设备中的运作方式。'],
    ['Control how your account works across Meta apps and devices. Learn more', '管理你的账户在各个 Meta 应用和设备中的运作方式。了解更多'],
    ['About your Meta Account', '关于你的 Meta 账户'],
    ["Learn what's new and what's staying the same.", '了解有哪些新变化以及保持不变的内容。'],
    ['Manage your settings across your profiles and Meta devices all in one place.', '在一处集中管理你在各个主页和 Meta 设备上的设置。'],
    ['Manage your connected experiences and account settings across Meta technologies.', '管理你在 Meta 各项技术中的互联体验和账户设置。'],
    ['Learn more', '了解更多'],
    ['See more', '查看更多'],
    ['Show more', '显示更多'],
    ['Show less', '收起'],
    ['Get started', '开始使用'],
    ['Not now', '暂不'],
    ['Skip', '跳过'],

    // Contact info modal
    ['Default contact info', '默认联系方式'],
    ["Use this to recognize your account across Meta apps. Changing your default won't change how you get notifications or log in.", '用于在不同 Meta 应用中识别你的账户。更改默认联系方式不会改变你接收通知或登录的方式。'],
    ['Preview', '预览'],
    ['Default', '默认'],
    ['Add or edit contact info', '添加或编辑联系方式'],
    ['Contact info', '联系方式'],
    ['Manage contact info', '管理联系方式'],
    ['Add new contact', '添加新联系方式'],
    ['Add email', '添加邮箱'],
    ['Add email address', '添加电子邮箱'],
    ['Add mobile number', '添加手机号'],
    ['Add phone number', '添加手机号'],
    ['Email', '邮箱'],
    ['Email address', '电子邮箱'],
    ['Mobile number', '手机号'],
    ['Phone number', '电话号码'],
    ['Delete email', '删除邮箱'],
    ['Delete phone number', '删除手机号'],
    ['Delete mobile number', '删除手机号'],
    ['Edit contact info', '编辑联系方式'],
    ['Confirmed', '已验证'],
    ['Unconfirmed', '未验证'],
    ['Pending confirmation', '等待验证'],
    ['Primary', '主要'],
    ['Used for login', '用于登录'],
    ['Confirm email', '验证邮箱'],
    ['Confirm mobile number', '验证手机号'],
    ['Choose where to add this email', '选择要添加此邮箱的账户'],
    ['Choose where to add this number', '选择要添加此手机号的账户'],

    // Security & login
    ['Change password', '更改密码'],
    ['Current password', '当前密码'],
    ['New password', '新密码'],
    ['Re-type new password', '再次输入新密码'],
    ['Confirm new password', '确认新密码'],
    ['Forgot password?', '忘记密码？'],
    ['Forgotten password?', '忘记密码？'],
    ['Forget password?', '忘记密码？'],
    ['Two-factor authentication', '双重验证'],
    ['Turn on two-factor authentication', '开启双重验证'],
    ['Passkey', '通行密钥'],
    ['Passkeys', '通行密钥'],
    ['Create a passkey', '创建通行密钥'],
    ['Manage passkeys', '管理通行密钥'],
    ['Saved login', '已保存的登录信息'],
    ["Where you're logged in", '登录设备与位置'],
    ['Devices', '设备'],
    ['Recognized devices', '已识别的设备'],
    ['Login alerts', '登录提醒'],
    ['Recent emails', '近期邮件'],
    ['Emails from Meta', '来自 Meta 的邮件'],
    ['Security checkup', '安全检查'],
    ['Security', '安全'],
    ['Other', '其他'],
    ['Select devices to log out', '选择要退出的设备'],
    ['Log out of other devices', '退出其他设备'],
    ['Log out', '退出登录'],
    ['Sign out', '退出登录'],
    ['Trust this device', '信任此设备'],
    ['Active now', '当前在线'],
    ['This device', '此设备'],
    ['Authentication app', '身份验证器应用'],
    ['Text message (SMS)', '短信验证码（SMS）'],
    ['Security key', '安全密钥'],
    ['Recovery codes', '恢复代码'],
    ['Backup codes', '备用代码'],
    ['Additional methods', '其他验证方式'],
    ['Manage your passwords, login preferences and recovery methods.', '管理你的密码、登录偏好和账户恢复方式。'],
    ['Change your password regularly to keep your account secure.', '定期更改密码以保障账户安全。'],

    // Personal details & ownership
    ['Name', '姓名'],
    ['Date of birth', '出生日期'],
    ['Birthday', '生日'],
    ['Identity confirmation', '身份确认'],
    ['Account ownership and control', '账户所有权与控制'],
    ['Manage your data, modify your legacy contact, deactivate or delete your accounts and profiles.', '管理你的数据、修改纪念联系人、停用或删除你的账户与主页。'],
    ['Deactivation or deletion', '停用或删除'],
    ['Deactivate or delete', '停用或删除'],
    ['Deactivate account', '停用账户'],
    ['Delete account', '删除账户'],
    ['Permanently delete', '永久删除'],
    ['Temporarily deactivate', '暂时停用'],
    ['Memorialization', '纪念账户'],
    ['Legacy contact', '纪念联系人'],
    ['Country', '国家/地区'],
    ['Region', '地区'],

    // Information & permissions
    ['Access your information', '访问你的信息'],
    ['Download your information', '下载你的信息'],
    ['Export your information', '导出你的信息'],
    ['Transfer a copy of your information', '传输信息副本'],
    ['Your activity off Meta technologies', '你在 Meta 技术外的动态'],
    ['Search history', '搜索记录'],
    ['Manage your information', '管理你的信息'],
    ['Upload contacts', '上传联系人'],
    ['Manage contacts', '管理联系人'],
    ['App and website activity', '应用与网站动态'],

    // Meta Pay & orders
    ['Orders and payments', '订单与支付'],
    ['Payment methods', '支付方式'],
    ['Add payment method', '添加支付方式'],
    ['Billing history', '账单记录'],
    ['Subscriptions', '订阅'],
    ['No active subscriptions', '暂无有效订阅'],
    ['Shipping address', '收货地址'],
    ['Transaction history', '交易记录'],

    // Connected experiences & ads
    ['Sharing across profiles', '跨主页分享'],
    ['Logging in with accounts', '使用账户登录'],
    ['Ad topics', '广告主题'],
    ['Ad settings', '广告设置'],
    ['Manage info', '管理信息'],
    ['Ads shown off Meta', '在 Meta 之外展示的广告'],
    ['Activity information from ad partners', '来自广告合作伙伴的动态信息'],

    // Common actions & statuses (EN)
    ['Save', '保存'],
    ['Save changes', '保存更改'],
    ['Cancel', '取消'],
    ['Done', '完成'],
    ['Confirm', '确认'],
    ['Continue', '继续'],
    ['Next', '下一步'],
    ['Back', '返回'],
    ['Close', '关闭'],
    ['Delete', '删除'],
    ['Remove', '移除'],
    ['Edit', '编辑'],
    ['Add', '添加'],
    ['Update', '更新'],
    ['Change', '更改'],
    ['Submit', '提交'],
    ['Apply', '应用'],
    ['Verify', '验证'],
    ['Send code', '发送验证码'],
    ['Enter code', '输入验证码'],
    ['Enter confirmation code', '输入验证码'],
    ['Resend code', '重新发送验证码'],
    ['Enter your password', '请输入你的密码'],
    ['Password', '密码'],
    ['Confirm password', '确认密码'],
    ['Yes', '是'],
    ['No', '否'],
    ['OK', '确定'],
    ['On', '开启'],
    ['Off', '关闭'],
    ['Enabled', '已开启'],
    ['Disabled', '已关闭'],
    ['Turn on', '开启'],
    ['Turn off', '关闭'],
    ['Try again', '重试'],
    ['Refresh', '刷新'],
    ['Search', '搜索'],
    ['Loading...', '加载中…'],
    ['Loading…', '加载中…'],
    ['Something went wrong', '出错了'],
    ['Something went wrong. Please try again.', '出错了，请重试。'],
    ['Saved', '已保存'],
    ['Updated', '已更新'],
    ['Added', '已添加'],
    ['Deleted', '已删除'],
    ['Error', '错误'],
    ['Warning', '警告'],
    ['Optional', '选填'],
    ['Required', '必填'],
    ['All', '全部'],
    ['None', '无'],
    ['Select all', '全选'],
    ['Copy', '复制'],
    ['Copied', '已复制'],
    ['View all', '查看全部'],
    ['See all', '查看全部'],
    ['Review', '查看'],
    ['Terms', '条款'],
    ['Privacy Policy', '隐私政策'],
    ['Cookies Policy', 'Cookie 政策'],

    // ==================== Japanese ====================
    // Brand & navigation (exact from screenshot + common Meta JP)
    ['Metaアカウント', 'Meta 账户'],
    ['Metaアカウントセンター', 'Meta 账户中心'],
    ['アカウントセンター', '账户中心'],
    ['アカウント設定', '账户设置'],
    ['ホーム', '首页'],
    ['プロフィール', '主页'],
    ['アカウント', '账户'],
    ['設定', '设置'],
    ['ログインとセキュリティ', '登录与安全'],
    ['パスワードとセキュリティ', '密码与安全'],
    ['個人の詳細', '个人详情'],
    ['個人の情報', '个人信息'],
    ['あなたの情報とアクセス許可', '你的信息与权限'],
    ['広告の好み', '广告偏好'],
    ['広告設定', '广告设置'],
    ['リンクされたエクスペリエンス', '互联体验'],
    ['つながり機能', '互联体验'],
    ['Metaペイ', 'Meta 支付'],
    ['アカウントを管理', '管理账户'],
    ['アカウントの管理', '管理账户'],
    ['管理', '管理'],
    ['お知らせ', '通知'],
    ['通知', '通知'],
    ['プライバシー', '隐私'],
    ['言語', '语言'],
    ['ヘルプ', '帮助'],
    ['ヘルプセンター', '帮助中心'],

    // Home screen & banner (exact from screenshot)
    ['Metaアカウントについて', '关于你的 Meta 账户'],
    ['新しくなった点や、これまでと同じ点についてご確認ください。', '了解有哪些新变化以及保持不变的内容。'],
    ['Metaのアプリとデバイスでのアカウントの設定を管理します。', '管理你的账户在各个 Meta 应用和设备中的设置。'],
    ['Metaのアプリとデバイスでのアカウントの設定を管理します。詳しくはこちら', '管理你的账户在各个 Meta 应用和设备中的设置。了解更多'],
    ['Metaのアプリやデバイス間で設定を1か所でまとめて管理できます。', '在一处集中管理你在各个主页和 Meta 设备上的设置。'],
    ['プロフィールとMetaデバイスの設定を1か所で管理できます。', '在一处集中管理你在各个主页和 Meta 设备上的设置。'],
    ['詳しくはこちら', '了解更多'],
    ['詳細を見る', '查看详情'],
    ['もっと見る', '查看更多'],
    ['さらに表示', '显示更多'],
    ['閉じる', '关闭'],
    ['はじめる', '开始使用'],
    ['開始する', '开始使用'],
    ['後で行う', '暂不'],
    ['スキップ', '跳过'],

    // Contact info (JP)
    ['デフォルトの連絡先情報', '默认联系方式'],
    ['デフォルトの連絡先', '默认联系方式'],
    ['連絡先情報', '联系方式'],
    ['連絡先情報の管理', '管理联系方式'],
    ['連絡先情報を追加または編集', '添加或编辑联系方式'],
    ['新しい連絡先を追加', '添加新联系方式'],
    ['メールアドレスを追加', '添加电子邮箱'],
    ['携帯電話番号を追加', '添加手机号'],
    ['電話番号を追加', '添加手机号'],
    ['メールアドレス', '电子邮箱'],
    ['携帯電話番号', '手机号'],
    ['電話番号', '电话号码'],
    ['メール', '邮箱'],
    ['メールアドレスを削除', '删除邮箱'],
    ['電話番号を削除', '删除手机号'],
    ['連絡先情報を編集', '编辑联系方式'],
    ['プレビュー', '预览'],
    ['デフォルト', '默认'],
    ['認証済み', '已验证'],
    ['確認済み', '已验证'],
    ['未認証', '未验证'],
    ['未確認', '未验证'],
    ['確認待ち', '等待验证'],
    ['メイン', '主要'],
    ['ログインに使用', '用于登录'],
    ['メールアドレスを認証', '验证邮箱'],
    ['メールアドレスの確認', '验证邮箱'],
    ['携帯電話番号を認証', '验证手机号'],
    ['Metaアプリ間でアカウントを識別するために使用されます。デフォルトを変更しても、通知の受け取り方法やログイン方法は変更されません。', '用于在不同 Meta 应用中识别你的账户。更改默认联系方式不会改变你接收通知或登录的方式。'],

    // Security & login (JP)
    ['パスワードの変更', '更改密码'],
    ['パスワードを変更', '更改密码'],
    ['現在のパスワード', '当前密码'],
    ['新しいパスワード', '新密码'],
    ['新しいパスワード(再入力)', '再次输入新密码'],
    ['新しいパスワード（再入力）', '再次输入新密码'],
    ['新しいパスワードの確認', '确认新密码'],
    ['パスワードを忘れた場合', '忘记密码？'],
    ['パスワードを忘れた場合?', '忘记密码？'],
    ['パスワードをお忘れですか？', '忘记密码？'],
    ['二段階認証', '双重验证'],
    ['二段階認証をオンにする', '开启双重验证'],
    ['パスキー', '通行密钥'],
    ['パスキーを作成', '创建通行密钥'],
    ['パスキーの管理', '管理通行密钥'],
    ['保存されたログイン情報', '已保存的登录信息'],
    ['ログインしている場所', '登录设备与位置'],
    ['ログイン中のデバイス', '登录设备'],
    ['デバイス', '设备'],
    ['ログインアラート', '登录提醒'],
    ['最近のメール', '近期邮件'],
    ['Metaからのメール', '来自 Meta 的邮件'],
    ['セキュリティチェック', '安全检查'],
    ['セキュリティ', '安全'],
    ['その他', '其他'],
    ['ログアウトするデバイスを選択', '选择要退出的设备'],
    ['他のデバイスからログアウト', '退出其他设备'],
    ['ログアウト', '退出登录'],
    ['このデバイスを信頼する', '信任此设备'],
    ['現在アクティブ', '当前在线'],
    ['オンライン', '当前在线'],
    ['このデバイス', '此设备'],
    ['認証アプリ', '身份验证器应用'],
    ['テキストメッセージ(SMS)', '短信验证码（SMS）'],
    ['テキストメッセージ（SMS）', '短信验证码（SMS）'],
    ['セキュリティキー', '安全密钥'],
    ['リカバリーコード', '恢复代码'],
    ['バックアップコード', '备用代码'],
    ['追加の方法', '其他验证方式'],

    // Personal details & ownership (JP)
    ['名前', '姓名'],
    ['氏名', '姓名'],
    ['生年月日', '出生日期'],
    ['誕生日', '生日'],
    ['本人確認', '身份确认'],
    ['アカウントの所有権とコントロール', '账户所有权与控制'],
    ['アカウントの利用解除または削除', '停用或删除账户'],
    ['利用解除または削除', '停用或删除'],
    ['アカウントを利用解除', '停用账户'],
    ['アカウントを削除', '删除账户'],
    ['完全に削除', '永久删除'],
    ['一時的に利用解除', '暂时停用'],
    ['追悼アカウント', '纪念账户'],
    ['国', '国家/地区'],
    ['地域', '地区'],

    // Information & permissions (JP)
    ['情報にアクセス', '访问你的信息'],
    ['情報をダウンロード', '下载你的信息'],
    ['情報をエクスポート', '导出你的信息'],
    ['情報のコピーを転送', '传输信息副本'],
    ['Metaテクノロジー外のアクティビティ', '你在 Meta 技术外的动态'],
    ['検索履歴', '搜索记录'],
    ['情報を管理', '管理你的信息'],
    ['連絡先をアップロード', '上传联系人'],
    ['連絡先を管理', '管理联系人'],

    // Meta Pay & orders (JP)
    ['注文と支払い', '订单与支付'],
    ['支払い方法', '支付方式'],
    ['支払い方法を追加', '添加支付方式'],
    ['お支払い履歴', '账单记录'],
    ['サブスクリプション', '订阅'],
    ['有効なサブスクリプションはありません', '暂无有效订阅'],
    ['配送先住所', '收货地址'],
    ['取引履歴', '交易记录'],

    // Common actions & statuses (JP)
    ['保存', '保存'],
    ['変更を保存', '保存更改'],
    ['キャンセル', '取消'],
    ['完了', '完成'],
    ['確認', '确认'],
    ['次へ', '下一步'],
    ['続行', '继续'],
    ['続ける', '继续'],
    ['戻る', '返回'],
    ['削除', '删除'],
    ['削除する', '删除'],
    ['編集', '编辑'],
    ['編集する', '编辑'],
    ['追加', '添加'],
    ['追加する', '添加'],
    ['更新', '更新'],
    ['変更', '更改'],
    ['送信', '提交'],
    ['適用', '应用'],
    ['認証', '验证'],
    ['コードを送信', '发送验证码'],
    ['コードを入力', '输入验证码'],
    ['認証コードを入力', '输入验证码'],
    ['コードを再送信', '重新发送验证码'],
    ['パスワードを入力', '请输入你的密码'],
    ['パスワード', '密码'],
    ['パスワードの確認', '确认密码'],
    ['はい', '是'],
    ['いいえ', '否'],
    ['オン', '开启'],
    ['オフ', '关闭'],
    ['有効', '已开启'],
    ['無効', '已关闭'],
    ['オンにする', '开启'],
    ['オフにする', '关闭'],
    ['再試行', '重试'],
    ['もう一度試す', '重试'],
    ['検索', '搜索'],
    ['読み込み中...', '加载中…'],
    ['読み込み中…', '加载中…'],
    ['エラーが発生しました', '出错了'],
    ['エラーが発生しました。もう一度お試しください。', '出错了，请重试。'],
    ['保存しました', '已保存'],
    ['更新しました', '已更新'],
    ['追加しました', '已添加'],
    ['削除しました', '已删除'],
    ['エラー', '错误'],
    ['警告', '警告'],
    ['任意', '选填'],
    ['必須', '必填'],
    ['すべて', '全部'],
    ['なし', '无'],
    ['すべて選択', '全选'],
    ['コピー', '复制'],
    ['コピーしました', '已复制'],
    ['すべて見る', '查看全部'],
    ['レビュー', '查看'],
    ['利用規約', '条款'],
    ['プライバシーポリシー', '隐私政策'],
    ['Cookieポリシー', 'Cookie 政策'],
  ]);

  const PATTERNS = [
    // EN
    [/^\+(\d+)\s+more$/i, '另有 $1 项'],
    [/^(\d+)\s+other\s+devices?$/i, '另有 $1 台设备'],
    [/^(\d+)\s+accounts?$/i, '$1 个账户'],
    [/^(\d+)\s+profiles?$/i, '$1 个主页'],
    [/^Last changed\s+(.+)$/i, '上次更改：$1'],
    [/^Added\s+on\s+(.+)$/i, '添加于 $1'],
    [/^Meta Account\s*·\s*(.+)$/i, 'Meta 账户 · $1'],
    // JP
    [/^他(\d+)件$/, '另有 $1 项'],
    [/^他の(\d+)台のデバイス$/, '另有 $1 台设备'],
    [/^(\d+)件のアカウント$/, '$1 个账户'],
    [/^(\d+)件のプロフィール$/, '$1 个主页'],
    [/^最終更新[:：]?\s*(.+)$/, '上次更新：$1'],
    [/^Metaアカウント\s*·\s*(.+)$/, 'Meta 账户 · $1'],
  ];

  const SKIP_TAGS = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'INPUT', 'TEXTAREA', 'CODE', 'PRE', 'OPTION']);
  const HAS_JP_RE = /[\u3040-\u30ff]/;

  function shouldSkipNode(node) {
    const el = node.parentElement;
    if (!el) return true;
    if (SKIP_TAGS.has(el.tagName)) return true;
    if (el.isContentEditable) return true;
    return false;
  }

  function translateString(raw) {
    if (!raw) return raw;
    const match = raw.match(/^(\s*)([\s\S]*?)(\s*)$/);
    if (!match) return raw;
    const [, lead, core, trail] = match;
    if (!core || core.length > 260) return raw;
    if (core.includes('@') || /^https?:\/\//i.test(core) || /^[\d\s.,:+\-/#]+$/.test(core)) {
      return raw;
    }
    const direct = EXACT.get(core);
    if (direct !== undefined) {
      return lead + direct + trail;
    }
    const norm = core.replace(/\s+/g, ' ');
    const normHit = EXACT.get(norm);
    if (normHit !== undefined) {
      return lead + normHit + trail;
    }
    if (HAS_JP_RE.test(core)) {
      const compact = core.replace(/\s+/g, '');
      const compactHit = EXACT.get(compact);
      if (compactHit !== undefined) {
        return lead + compactHit + trail;
      }
      for (let i = 0; i < PATTERNS.length; i++) {
        const [re, rep] = PATTERNS[i];
        if (re.test(compact)) {
          return lead + compact.replace(re, rep) + trail;
        }
      }
    }
    for (let i = 0; i < PATTERNS.length; i++) {
      const [re, rep] = PATTERNS[i];
      if (re.test(norm)) {
        return lead + norm.replace(re, rep) + trail;
      }
    }
    return raw;
  }

  let applying = false;

  function translateTextNode(node) {
    if (!node || node.nodeType !== Node.TEXT_NODE) return;
    if (shouldSkipNode(node)) return;
    const cur = node.nodeValue;
    if (!cur) return;
    const next = translateString(cur);
    if (next !== cur) {
      node.nodeValue = next;
    }
  }

  function translateSubtree(root) {
    if (!root) return;
    if (root.nodeType === Node.TEXT_NODE) {
      translateTextNode(root);
      return;
    }
    if (root.nodeType !== Node.ELEMENT_NODE && root.nodeType !== Node.DOCUMENT_NODE) return;
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    let n = walker.nextNode();
    while (n) {
      translateTextNode(n);
      n = walker.nextNode();
    }
  }

  function applyTitle() {
    if (!document.title) return;
    const next = translateString(document.title);
    if (next !== document.title) {
      document.title = next;
    }
  }

  function rescan() {
    if (applying || !document.body) return;
    applying = true;
    try {
      applyTitle();
      translateSubtree(document.body);
    } catch (_) {}
    applying = false;
  }

  window.__diehaoMetaZhRescan = rescan;

  const pendingRoots = new Set();
  let scheduled = false;

  function flush() {
    scheduled = false;
    if (applying) return;
    applying = true;
    try {
      applyTitle();
      for (const r of pendingRoots) {
        translateSubtree(r);
      }
      pendingRoots.clear();
    } catch (_) {
      pendingRoots.clear();
    } finally {
      applying = false;
    }
  }

  function scheduleRoot(root) {
    if (root) pendingRoots.add(root);
    if (scheduled) return;
    scheduled = true;
    if (typeof window.requestAnimationFrame === 'function') {
      window.requestAnimationFrame(flush);
    } else {
      window.setTimeout(flush, 16);
    }
  }

  function start() {
    rescan();
    const obs = new MutationObserver((mutations) => {
      if (applying) return;
      for (const m of mutations) {
        if (m.type === 'characterData') {
          scheduleRoot(m.target);
        } else if (m.type === 'childList') {
          for (const node of m.addedNodes) {
            scheduleRoot(node);
          }
        }
      }
    });
    obs.observe(document.documentElement || document.body, {
      childList: true,
      subtree: true,
      characterData: true,
    });
    // One extra pass after initial SPA hydration settles
    window.setTimeout(rescan, 600);
    window.setTimeout(rescan, 1800);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start, { once: true });
  } else {
    start();
  }
})();
"#;

#[cfg(test)]
mod tests {
  use super::META_ACCOUNTS_CENTER_ZH_JS;

  #[test]
  fn meta_zh_patch_is_scoped_and_covers_en_and_jp() {
    assert!(META_ACCOUNTS_CENTER_ZH_JS.contains("host !== 'accountscenter.meta.com'"));
    assert!(META_ACCOUNTS_CENTER_ZH_JS.contains("Default contact info"));
    assert!(META_ACCOUNTS_CENTER_ZH_JS.contains("默认联系方式"));
    assert!(META_ACCOUNTS_CENTER_ZH_JS.contains("Metaアカウントについて"));
    assert!(META_ACCOUNTS_CENTER_ZH_JS.contains("詳しくはこちら"));
  }
}

// Fork customization: lightweight, read-only Chinese UI overlay for accountscenter.meta.com.
// Only modifies visible text nodes in the popup DOM; does not alter requests, cookies, or browser fingerprint.

pub const META_ACCOUNTS_CENTER_ZH_JS: &str = r#"
(() => {
  if (window.__diehaoMetaZhInstalled) return;
  const host = (location.hostname || '').toLowerCase();
  if (host !== 'accountscenter.meta.com') return;
  window.__diehaoMetaZhInstalled = true;

  const EXACT = new Map([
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

    // Contact info modal (Default contact info)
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

    // Personal details & account ownership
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

    // Common actions & statuses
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
  ]);

  const PATTERNS = [
    [/^\+(\d+)\s+more$/i, '另有 $1 项'],
    [/^(\d+)\s+other\s+devices?$/i, '另有 $1 台设备'],
    [/^(\d+)\s+accounts?$/i, '$1 个账户'],
    [/^(\d+)\s+profiles?$/i, '$1 个主页'],
    [/^Last changed\s+(.+)$/i, '上次更改：$1'],
    [/^Added\s+on\s+(.+)$/i, '添加于 $1'],
    [/^Meta Account\s*·\s*(.+)$/i, 'Meta 账户 · $1'],
  ];

  const SKIP_TAGS = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'INPUT', 'TEXTAREA', 'CODE', 'PRE', 'OPTION']);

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
    // Skip emails, URLs, or pure numbers
    if (core.includes('@') || /^https?:\/\//i.test(core) || /^[\d\s.,:+\-/#]+$/.test(core)) {
      return raw;
    }
    const direct = EXACT.get(core);
    if (direct !== undefined) {
      return lead + direct + trail;
    }
    // Normalized single-space lookup
    const norm = core.replace(/\s+/g, ' ');
    const normHit = EXACT.get(norm);
    if (normHit !== undefined) {
      return lead + normHit + trail;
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
    if (document.body) {
      applying = true;
      try {
        applyTitle();
        translateSubtree(document.body);
      } catch (_) {}
      applying = false;
    }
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
  fn meta_zh_patch_is_scoped_to_accountscenter() {
    assert!(META_ACCOUNTS_CENTER_ZH_JS.contains("host !== 'accountscenter.meta.com'"));
    assert!(META_ACCOUNTS_CENTER_ZH_JS.contains("Default contact info"));
    assert!(META_ACCOUNTS_CENTER_ZH_JS.contains("默认联系方式"));
  }
}

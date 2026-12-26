(function (root, factory) {
  const moduleApi = factory(root);
  if (typeof module === 'object' && module.exports) module.exports = moduleApi;
  root.MediaSubSubscriptions = moduleApi;
})(typeof globalThis !== 'undefined' ? globalThis : window, function (root) {
  'use strict';

  const api = root.MediaSubApi || {};
  const {apiData, apiFetch} = api;
  const mediaFormatters = root.MediaSubFormatters || {};
  const subscriptionDetailTools = root.MediaSubSubscriptionDetail || {};
  const sourceSwitchTools = root.MediaSubSourceSwitch || {};
  const automationEventTools = root.MediaSubAutomationEvents || {};
  const ux = root.MediaSubUx || {};

  const DEFAULT_EXCLUDE_KEYWORDS = '预告, 花絮, 解说, 彩蛋, trailer, preview';

  // 剧名清洗词表，与 Rust 侧 src/services/title_normalize.rs 的 NOISE_CORE /
  // NOISE_TOKEN_EXTRA 保持一致。分两类是刻意的：
  //   - core 可以匹配 token 的尾缀（`4K修复版`、`1080p`、`国语中字`）；
  //   - extra 只允许整 token 匹配，否则 `ts` 会切掉 `Robots`、`ma` 会切掉 `Drama`。
  const TITLE_NOISE_CORE = [
    '\\d{3,4}[pi]', '[248]k', 'uhd', 'fhd', 'hdr10', 'hdr', 'sdr', 'dovi', '\\d+\\s*帧',
    'web[\\s-]?dl', 'web[\\s-]?rip', 'blu[\\s-]?ray', 'bdrip', 'brrip', 'hdtv', 'tvrip',
    'dvdrip', 'hdrip', 'remux', 'h\\.?26[45]', 'x26[45]', 'hevc', 'avc', 'av1',
    '10bit', '8bit', 'aac', 'ac3', 'dts', 'flac', 'truehd', 'atmos',
    '国粤双语', '国语中字', '中文字幕', '内嵌字幕', '外挂字幕', '简繁外挂', '简繁', '简中', '繁中',
    '双语', '国语', '国配', '粤语', '中配', '台配', '韩语', '日语', '英语', '原声', '中字', '字幕',
    '内嵌', '外挂',
    '导演剪辑版', '未删减版', '未删减', '修复版', '重制版', '高清版', '完整版', '纯净版', '收藏版',
    '加长版', '特别版', '纪念版', '高码率', '低码率', '高帧率', '超高清', '高码', '低码', '高帧',
    '杜比视界', '杜比', '无损', '原盘', '蓝光', '高清', '标清',
    '第\\s*[0-9一二三四五六七八九十百两]+\\s*[季期部]',
    '第\\s*[0-9一二三四五六七八九十百两]+\\s*[集话話回]',
    '全\\s*\\d+\\s*[集话話回]', '共\\s*\\d+\\s*[集话話回]', '全\\s*\\d+\\s*季', '\\d+\\s*[集话話回]',
    's\\d{1,2}(?:\\s*[-~～到至]\\s*s?\\d{1,2})?', 'season\\s*\\d+(?:\\s*[-~～到至]\\s*\\d+)?',
    '全集', '合集', '完结', '已完结', '连载', '更新中', '更新至.*', '更至.*', '年番', '番外',
    '剧场版', '电视剧', '电影版', '纪录片', '综艺', '国漫', '日漫', '美剧', '英剧', '韩剧', '日剧',
    '港剧', '台剧', '泰剧', '国产剧', 'imax', '3d', '4d', '2d',
  ].join('|');
  const TITLE_NOISE_EXTRA = [
    'hd', 'sd', 'fhd', 'uhd', 'hq', 'dl', 'web', 'webdl', 'bd', 'br', 'bdr', 'ts', 'tc', 'hc',
    'sp', 'ma', 'dv', 'ova', 'oad', 'ncop', 'nced', 'op', 'ed', '\\d{3,4}', '(?:19|20)\\d{2}',
  ].join('|');
  // 季集/进度尾缀常含空格（`Season 1`、`全 24 集`），需在整串上清除。
  const TITLE_SPACED_TAIL =
    'season\\s*\\d+(?:\\s*[-~～到至]\\s*\\d+)?|s\\d{1,2}(?:\\s*[-~～到至]\\s*s?\\d{1,2})?|'
    + '第\\s*[0-9一二三四五六七八九十百两]+\\s*[季期部]|'
    + '全\\s*\\d+\\s*[集话話回]|共\\s*\\d+\\s*[集话話回]|全\\s*\\d+\\s*季|'
    + '更新至.*|更至.*|更新中|连载|年番';

  const titleNoiseCoreRe = new RegExp('^(?:' + TITLE_NOISE_CORE + ')$', 'i');
  const titleNoiseExtraRe = new RegExp('^(?:' + TITLE_NOISE_EXTRA + ')$', 'i');
  const titleNoiseSuffixRe = new RegExp('(?:' + TITLE_NOISE_CORE + ')$', 'i');
  const spacedTitleTailRe = new RegExp('(?:\\s*(?:' + TITLE_SPACED_TAIL + '))+$', 'i');
  // 标题前方的 emoji / 装饰符号（如 🗄 📺 ★）
  const leadingDecorationRe = /^[\s\u2000-\u206f\u2190-\u21ff\u2300-\u23ff\u2460-\u24ff\u2500-\u27bf\u2900-\u297f\u2b00-\u2bff\u3000-\u303f\ufe00-\ufe0f\u{1f000}-\u{1faff}★☆✦✧✪✩❖※◆◇■□●○◎◉♦♠♣♥▶▷◀◁►◄▲△▼▽✓✔✕✖✗✘#@~`^*=+|\\/<>{}[\]]+/u;

  // newSubscription 表单字段的唯一来源：初始化、重置、创建、编辑都从这里展开，
  // 新增字段只需在此补默认值，再在需要的入口覆盖。
  function blankSubscriptionForm() {
    return {
      title: '',
      url: '',
      password: '',
      original_url: '',
      original_password: '',
      original_current_episode: 0,
      original_known_episode_count: 0,
      original_transferred_count: 0,
      original_start_episode_number: '',
      media_type: 'series',
      preferred_resolution: '',
      movie_file_key: '',
      season: 1,
      season_input: '1',
      season_end: null,
      season_list: null,
      source_title: '',
      metadata_year_hint: null,
      target_path: '',
      target_fid: '0',
      target_dir_name: '',
      rename_template: '',
      custom_dir: false,
      custom_rename: false,
      notify_only: false,
      sync_download_enabled: false,
      sync_download_dir: '',
      metadata: null,
      include_keywords_text: '',
      exclude_keywords_text: DEFAULT_EXCLUDE_KEYWORDS,
      match_regex: '',
      episode_regex: '',
      source_search_keywords_text: '',
      source_exclude_keywords_text: '',
      source_prefer_keywords_text: '',
      ignore_extensions: false,
      rename_regex: '',
      rename_replacement: '',
      only_latest: false,
      skip_existing_transferred: true,
      duplicate_episode_strategy: 'highest_quality',
      conflict_strategy: 'skip',
      auto_create_target_dir: true,
      start_episode_number: '',
      keep_progress_on_source_change: true,
      continue_from_current_episode: true,
      finish_after_episode: '',
      check_interval_minutes: 60,
      rule_preset_id: '',
      preview_samples: '',
      preview_files: [],
      preview_use_source_probe: false
    };
  }

  function createStore() {
    let activeMetadataSearch = null;
    let magicTitleGeneration = 0;
    return {
    subscriptions: [],
    /// 请求序号：SSE 联动、手动检查、顶栏刷新并发触发时丢弃过期响应。
    subscriptionsRequestId: 0,
    /// 最近一次成功加载订阅列表的时间戳，供「进入订阅页按 TTL 刷新」使用。
    subscriptionsLastLoadedAt: 0,
    /// 订阅编辑器的季度探测：把「手填季号」换成「勾选检测到的季度」。
    subscriptionSeasons: [],
    selectedSubscriptionSeasons: [],
    subscriptionSeasonsDetected: false,
    subscriptionSeasonsDetecting: false,
    subscriptionSeasonsError: '',
    subscriptionSeasonsMessage: '',
    subscriptionSeasonsUnspecified: 0,
    // 探测结果里的季号是推断的（分享无任何季度标记，按第一季处理）而非显式标注
    subscriptionSeasonsInferred: false,
    subscriptionSeasonsRequestId: 0,
    subscriptionSeasonsRequestKey: '',
    subscriptionResourcesKey: '',
    subscriptionQualities: [],
    subscriptionMediaFiles: [],
    subscriptionProbePartial: false,
    subscriptionQualityConfirmed: false,
    subscriptionSaving: false,
    lastCheckResult: null,
    checkingAllSubscriptions: false,
    scrapingAllMetadata: false,
    showSubscriptionDialog: false,
    subscriptionStatusTab: 'active',
    subscriptionViewMode: 'poster',
    subscriptionVisibleLimit: 100,
    selectedSubscriptionIds: [],
    /// 手机上「更多」工具区（批量操作、全选、视图切换）是否展开；桌面端常显。
    subscriptionToolsOpen: false,
    subscriptionBatchLoading: false,
    subscriptionActionMenuId: '',
    selectedSubscriptionId: '',
    subscriptionDetail: null,
    subscriptionDetailLoading: false,
    subscriptionDetailRequestId: 0,
    subscriptionDetailError: '',
    subscriptionAutomationPipeline: null,
    subscriptionAutomationLoading: false,
    subscriptionAutomationError: '',
    automationRetryingId: '',
    subscriptionEpisodeFilter: 'all',
    subscriptionActivityLimit: 20,
    subscriptionStatusTabs: [
      {id: 'active', name: '追更中'},
      {id: 'invalid', name: '已失效'},
      {id: 'completed', name: '已完结'}
    ],
    subscriptionMode: 'once',  // 'once' 或 'continuous'
    subscriptionSeriesMode: 'continuous',
    subscriptionSeriesSyncDownload: false,
    subscriptionDialogTab: 'content',
    subscriptionEditingId: null,
    showSourceSwitchDialog: false,
    sourceSwitchSubscriptionId: '',
    sourceSwitchSubscriptionTitle: '',
    sourceSwitchCandidates: [],
    sourceSwitchLoading: false,
    sourceSwitchSearching: false,
    sourceSwitchApplyingId: '',
    sourceSwitchPreviewingId: '',
    sourceSwitchPreview: null,
    sourceSwitchHistory: [],
    sourceSwitchHistoryLoading: false,
    sourceSwitchRollbackLoading: false,
    sourceSwitchError: '',
    currentSearchResult: null,  // 当前操作的搜索结果
    metadataSearching: false,
    metadataResults: [],
    metadataSearchMessage: '',
    metadataSearchQueries: [],
    showManualMetadataDialog: false,
    manualMetadataSubscriptionId: '',
    manualMetadataSubscriptionTitle: '',
    manualMetadataQuery: '',
    manualMetadataMediaType: 'series',
    manualMetadataSearching: false,
    manualMetadataApplying: false,
    manualMetadataResults: [],
    renamePreviewLoading: false,
    renamePreview: null,
    renamePreviewError: '',
    renamePreviewScope: 'matched',
    renamePreviewCollapsedSeasons: {},
    newSubscription: blankSubscriptionForm(),

    // 通知
    showTransferModal: false,
    transferingForSubscription: false,
    transferTargetResult: null,
    /// 目录浏览请求序号：丢弃过期响应，防止列表与选中目录分裂。
    transferBrowseRequestId: 0,
    aria2DirRequestId: 0,
    transferTargetFid: '0',
    transferTargetPath: '根目录',
    transferBrowseItems: [],
    transferBrowseFidStack: [{fid: '0', name: '根目录'}],
    showAria2DirDialog: false,
    aria2DirItems: [],
    aria2DirRoot: '',
    aria2DirCurrent: '',
    aria2DirParent: '',
    aria2DirLoading: false,
    aria2DirError: '',
    ruleCenter: {
      preset_id: '',
      preset_name: '',
      preset_description: '',
      media_type: 'series',
      season: 1,
      season_input: '1',
      season_end: null,
      season_list: null,
      title: '示例剧集',
      rename_template: '{title}.S{season}E{episode}.{ext}',
      include_keywords_text: '',
      exclude_keywords_text: '',
      match_regex: '',
      episode_regex: '',
      source_search_keywords_text: '',
      source_exclude_keywords_text: '',
      source_prefer_keywords_text: '',
      rename_regex: '',
      rename_replacement: '',
      ignore_extensions: false,
      only_latest: false,
      skip_existing_transferred: true,
      duplicate_episode_strategy: 'highest_quality',
      conflict_strategy: 'skip',
      finish_after_episode: '',
      samples: '178重置版.mp4\n第179话.mp4\nShow.S01E180.1080p.mkv'
    },
    ruleCenterPreview: null,
    ruleCenterPreviewLoading: false,
    ruleCenterPreviewError: '',

    // 设置
    get subscriptionWizardSteps() {
      if (this.newSubscription.media_type === 'movie' && !this.subscriptionEditingId) {
        return [{id: 'content', name: '选择片源'}, {id: 'download', name: '下载保存'}];
      }
      const steps = [{id: 'content', name: '订阅内容'}];
      if (this.subscriptionMode === 'continuous' || this.subscriptionEditingId) {
        steps.push({id: 'rename', name: '高级规则'});
        steps.push({id: 'download', name: '下载'});
      }
      return steps;
    },

    get rulePresets() {
      const presets = Array.isArray(this.settings.rule_presets) && (this.settings.rule_presets.length || this.settingsLoaded)
        ? this.settings.rule_presets
        : this.defaultRulePresets();
      return presets.map(preset => this.normalizeRulePreset(preset));
    },

    defaultExcludeKeywords() {
      return DEFAULT_EXCLUDE_KEYWORDS;
    },

    setSubscriptionMode(mode) {
      this.subscriptionMode = this.newSubscription.media_type === 'movie' ? 'once' : mode;
      if (this.subscriptionMode === 'once') {
        this.subscriptionDialogTab = 'content';
      }
    },

    // 打开/重置订阅对话框时共用的状态复位
    prepareSubscriptionDialog({mode = 'continuous', editingId = null, searchResult = null} = {}) {
      magicTitleGeneration += 1;
      this.cancelMetadataSearch();
      this.metadataResults = [];
      this.metadataSearchMessage = '';
      this.metadataSearchQueries = [];
      this.subscriptionEditingId = editingId;
      this.subscriptionMode = mode;
      this.subscriptionSeriesMode = mode;
      this.subscriptionSeriesSyncDownload = false;
      this.subscriptionDialogTab = 'content';
      this.currentSearchResult = searchResult;
      this.renamePreview = null;
      this.renamePreviewError = '';
      this.renamePreviewScope = 'matched';
    },

    resetSubscriptionForm() {
      this.prepareSubscriptionDialog();
      this.newSubscription = {
        ...blankSubscriptionForm(),
        check_interval_minutes: Number(this.settings.subscription_check_interval_minutes || 60)
      };
    },

    openBlankSubscriptionDialog() {
      this.resetSubscriptionForm();
      this.resetSubscriptionSeasons();
      this.showSubscriptionDialog = true;
    },

    sampleFilesFromSearchResult(result) {
      const files = (result && result.probe_info && result.probe_info.files) || [];
      return files.filter(file => !file.is_dir).map(file => this.previewFileDisplayPath(file)).join('\n');
    },

    previewFilesFromSearchResult(result) {
      const files = (result && result.probe_info && result.probe_info.files) || [];
      return files.filter(file => !file.is_dir).map(file => ({
        name: file.name || '',
        fid: file.fid || file.file_key || '',
        is_dir: false,
        size: Number(file.size || 0),
        parent_path: file.parent_path || '',
        updated_at: file.updated_at || null
      }));
    },

    previewFileDisplayPath(file) {
      const parent = String(file && file.parent_path || '').replace(/^\/+|\/+$/g, '');
      const name = String(file && file.name || '').replace(/^\/+/, '');
      return parent ? `${parent}/${name}` : name;
    },

    searchResultTitle(result) {
      return String(
        (result && (result.display_title || result.note || result.title || result.name || result.file_name || result.url)) || ''
      ).trim();
    },

    searchResultValidityBadgeClass(result) {
      const validity = this.searchResultInsights(result).validity;
      if (validity === true) return 'badge badge-success';
      if (validity === false) return 'badge badge-danger';
      return 'badge badge-muted';
    },

    searchResultValidityLabel(result) {
      return this.searchResultInsights(result).validityLabel;
    },

    // 本地极薄回退；权威实现在 Rust /api/utils/normalize-title。
    // 结构必须与 Rust 侧一致（分隔符归一化 → 双语选择 → 含空格尾缀 → 噪声 token 逐个剥离），
    // 否则后端不可达时表单预填的剧名会与保存后的清洗结果不一致。
    inferSubscriptionTitle(rawTitle) {
      const original = String(rawTitle || '').trim();
      if (!original || /^https?:\/\//i.test(original)) return original;

      const plain = this.stripTitleBrackets(original);
      let cleaned = this.pickPrimaryTitleSegment(plain);
      cleaned = cleaned.replace(spacedTitleTailRe, '').trim();
      cleaned = this.stripTitleNoiseTokens(cleaned);
      cleaned = cleaned.replace(/\s+/g, ' ').trim();
      cleaned = cleaned.replace(leadingDecorationRe, '').trim();
      return cleaned || original;
    },

    // 丢弃括号内容；`.`/`_` 与「不在字母数字之间」的 `-` 归一化为空格。
    // `-` 在 ASCII 字母数字之间时保留，避免把 WEB-DL / Spider-Man / S01-S04 拆散。
    stripTitleBrackets(value) {
      const chars = Array.from(String(value || ''));
      let depth = 0;
      let out = '';
      for (let i = 0; i < chars.length; i += 1) {
        const ch = chars[i];
        if ('[【(（《'.includes(ch)) { depth += 1; continue; }
        if (']】)）》'.includes(ch)) { depth = Math.max(0, depth - 1); continue; }
        if (depth > 0) continue;
        if (ch === '.' || ch === '_') { out += ' '; continue; }
        if (ch === '-') {
          const prev = chars[i - 1];
          const next = chars[i + 1];
          const hyphenated = !!prev && !!next && /[A-Za-z0-9]/.test(prev) && /[A-Za-z0-9]/.test(next);
          out += hyphenated ? '-' : ' ';
          continue;
        }
        out += ch;
      }
      return out.replace(/\s+/g, ' ').trim();
    },

    // 中日/中英并列时挑出唯一的纯中文段。
    // 关键：不因标题内部出现假名就截断——`鬼滅の刃`、`四月は君の嘘` 必须原样保留。
    pickPrimaryTitleSegment(value) {
      const title = String(value || '').trim();
      if (!title) return '';
      const isCjk = ch => (ch >= '\u4e00' && ch <= '\u9fff') || (ch >= '\u3400' && ch <= '\u4dbf');
      const isKana = ch => ch >= '\u3040' && ch <= '\u30ff';
      const isPureCjk = seg => Array.from(seg).some(isCjk)
        && !Array.from(seg).some(ch => /[A-Za-z]/.test(ch) || isKana(ch));
      const isOtherLanguage = seg => Array.from(seg).some(ch => /[A-Za-z]/.test(ch) || isKana(ch));
      const sole = segments => {
        const list = segments.filter(Boolean);
        if (list.filter(isPureCjk).length !== 1) return null;
        if (!list.some(seg => !isPureCjk(seg) && isOtherLanguage(seg))) return null;
        return list.find(isPureCjk) || null;
      };
      const bySeparator = title.split(/[|/／]/).map(s => s.trim()).filter(Boolean);
      if (bySeparator.length > 1) {
        const pick = sole(bySeparator);
        if (pick) return pick;
      }
      const bySpace = title.split(/\s+/).filter(Boolean);
      if (bySpace.length > 1) {
        const pick = sole(bySpace);
        if (pick) return pick;
      }
      return title;
    },

    // 从尾部逐个 token 剥离噪声；遇到第一个非噪声 token 停止。
    // 必须逐个判断：`信号 1080p 韩语中字` 里 `韩语` 若不在词表中，
    // 「整段尾缀全部匹配」的写法会把 `1080p` 一起留在标题里。
    stripTitleNoiseTokens(value) {
      const tokens = String(value || '').split(/\s+/).filter(Boolean);
      const classify = token => {
        if (titleNoiseCoreRe.test(token) || titleNoiseExtraRe.test(token)) return {kind: 'whole'};
        const match = token.match(titleNoiseSuffixRe);
        if (match && match.index > 0) {
          return {kind: 'suffix', rest: token.slice(0, match.index).trim()};
        }
        return {kind: 'clean'};
      };
      while (tokens.length > 1) {
        const verdict = classify(tokens[tokens.length - 1]);
        if (verdict.kind === 'clean') break;
        tokens.pop();
        if (verdict.kind === 'suffix' && verdict.rest) tokens.push(verdict.rest);
      }
      while (tokens.length > 1) {
        if (classify(tokens[0]).kind !== 'whole') break;
        tokens.shift();
      }
      return tokens.join(' ');
    },

    async normalizeTitleRemote(rawTitle) {
      const original = String(rawTitle || '').trim();
      if (!original || /^https?:\/\//i.test(original)) {
        return {original, normalized: original, changed: false};
      }
      try {
        const data = await apiData('/api/utils/normalize-title', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({title: original})
        });
        return {
          original: data.original || original,
          normalized: data.normalized || original,
          changed: !!data.changed,
          year: Number.isInteger(data.year) ? data.year : null,
          season: Number.isInteger(data.season) && data.season > 0 ? data.season : null,
          season_end: Number.isInteger(data.season_end) && data.season_end > 0 ? data.season_end : null
        };
      } catch (_) {
        const normalized = this.inferSubscriptionTitle(original);
        return {original, normalized, changed: normalized !== original, year: null, season: null, season_end: null};
      }
    },

    /// 把清洗结果里的年份 / 季号提示写进表单：
    /// - 年份存到 `metadata_year_hint`，元数据搜索用它区分同名翻拍；
    /// - 季号只在用户**没有手动改过**季输入（仍是默认的 `1`）时回填，
    ///   `《庆余年》第二季` 这样的分享不该再让用户手填一次 2。
    applyTitleHints(result) {
      if (!result || !this.newSubscription) return;
      // Re-normalizing an already cleaned title must not erase its original year.
      if (result.year) this.newSubscription.metadata_year_hint = result.year;
      const season = result.season;
      if (!season) return;
      const current = String(this.newSubscription.season_input == null ? '' : this.newSubscription.season_input).trim();
      if (current && current !== '1') return;
      if (Array.isArray(this.newSubscription.season_list) && this.newSubscription.season_list.length) return;
      const end = result.season_end && result.season_end > season ? result.season_end : null;
      this.newSubscription.season = season;
      this.newSubscription.season_end = end;
      this.newSubscription.season_list = null;
      this.newSubscription.season_input = end ? `${season}-${end}` : String(season);
      if (Array.isArray(this.subscriptionSeasons) && this.subscriptionSeasons.length
        && typeof this.applyDefaultSeasonSelection === 'function') {
        this.applyDefaultSeasonSelection();
      }
    },

    async applyMagicTitleMatch(options = {}) {
      const silent = !!options.silent;
      const form = this.newSubscription;
      const generation = ++magicTitleGeneration;
      const dialogWasOpen = this.showSubscriptionDialog;
      const raw = String(form.title || '').trim();
      if (!raw || /^https?:\/\//i.test(raw)) return raw;
      if (!form.source_title) form.source_title = raw;
      const result = await this.normalizeTitleRemote(raw);
      if (generation !== magicTitleGeneration || this.newSubscription !== form || form.title.trim() !== raw
        || (dialogWasOpen && !this.showSubscriptionDialog)) return raw;
      const cleaned = result.normalized || raw;
      this.applyTitleHints(result);
      if (cleaned && cleaned !== raw) {
        this.newSubscription.title = cleaned;
        if (!silent) this.showNotification('info', `已识别剧名：${cleaned}`);
      } else if (!silent) {
        this.showNotification('info', '标题已是干净剧名，无需再处理');
      }
      // 标题清洗和 TMDB 搜索必须串行完成。创建订阅时如果只触发而不
      // 等待搜索，用户快速点击保存会把带有画质后缀的查询结果遗漏掉。
      if (this.metadataSearchAvailable && this.metadataSearchAvailable()
        && typeof this.searchMetadataForSubscription === 'function') {
        await this.searchMetadataForSubscription(true);
      }
      return form.title || cleaned || raw;
    },

    // 打开订阅对话框（支持立即转存或连续订阅）
    openSubscriptionDialog(result, mode = 'once') {
      if (!this.settings.quark_cookie && !this.settings.quark_cookie_configured) {
        this.showNotification('error', '请先在设置中配置夸克 Cookie');
        return;
      }

      this.prepareSubscriptionDialog({mode, searchResult: result});
      const sourceTitle = this.searchResultTitle(result);
      const rawTitle = result && (result.note || result.title || sourceTitle) || sourceTitle;
      this.newSubscription = {
        ...blankSubscriptionForm(),
        media_type: ['movie', 'series', 'anime'].includes(result.media_type) ? result.media_type : 'series',
        title: this.inferSubscriptionTitle(sourceTitle),
        source_title: rawTitle,
        url: result.url,
        password: result.password || '',
        original_url: result.url,
        original_password: result.password || '',
        check_interval_minutes: Number(this.settings.subscription_check_interval_minutes || 60),
        preview_samples: this.sampleFilesFromSearchResult(result),
        preview_files: this.previewFilesFromSearchResult(result),
        preview_use_source_probe: true
      };
      this.showSubscriptionDialog = true;
      this.metadataResults = [];
      this.resetSubscriptionSeasons();
      if (this.newSubscription.media_type === 'movie') this.newSubscription.sync_download_enabled = !!this.settings.aria2_rpc_url;
      this.updateSubscriptionDefaults();
      // 分享链接已就绪：自动探测有哪些季度，供用户勾选。
      this.detectSubscriptionSeasons();
      // 即使搜索结果带 display_title 也再次走权威清洗；上游旧缓存可能仍
      // 保留「4K 高码率」等后缀，直接使用会降低 TMDB 命中率。
      const form = this.newSubscription;
      const generation = magicTitleGeneration;
      const initialTitle = form.title;
      this.normalizeTitleRemote(sourceTitle || rawTitle).then(normalized => {
        if (!normalized || !normalized.normalized) return;
        if (generation !== magicTitleGeneration || this.newSubscription !== form || !this.showSubscriptionDialog) return;
        // Do not apply the old title's hints to later manual input.
        if (form.title === initialTitle) {
          this.applyTitleHints(normalized);
          form.title = normalized.normalized;
        }
        return this.searchMetadataForSubscription(true);
      }).catch(() => {});
      if (this.newSubscription.preview_samples) this.previewSubscriptionRename(true);
    },

    openEditSubscriptionDialog(sub) {
      const rules = sub.rules || {};
      this.prepareSubscriptionDialog({editingId: sub.id});
      const seasonStart = this.normalizeSeason(sub.season);
      const seasonEnd = sub.season_end != null ? this.normalizeSeason(sub.season_end) : seasonStart;
      this.newSubscription = {
        ...blankSubscriptionForm(),
        title: sub.title || '',
        url: sub.url || '',
        password: sub.password || '',
        original_url: sub.url || '',
        original_password: sub.password || '',
        original_current_episode: Number(sub.current_episode_number || 0),
        original_known_episode_count: Array.isArray(sub.known_episodes) ? sub.known_episodes.length : 0,
        original_transferred_count: Array.isArray(sub.transferred_file_keys) ? sub.transferred_file_keys.length : (Array.isArray(sub.transferred_files) ? sub.transferred_files.length : 0),
        original_start_episode_number: sub.start_episode_number || '',
        media_type: sub.media_type || 'series',
        preferred_resolution: rules.preferred_resolution || '',
        season: seasonStart,
        // 跳季集合优先显示为逗号语法（'1,3'）：仅回显区间会让一次普通
        // 保存把集合静默改回全区间。
        season_input: (function () {
          const list = Array.isArray(sub.season_list)
            ? sub.season_list.map(Number).filter(value => value > 0).sort((a, b) => a - b)
            : null;
          if (list && list.length > 1) return list.join(',');
          return seasonEnd > seasonStart ? `${seasonStart}-${seasonEnd}` : String(seasonStart);
        })(),
        season_end: sub.season_end != null ? seasonEnd : null,
        season_list: Array.isArray(sub.season_list) && sub.season_list.length ? [...sub.season_list] : null,
        source_title: sub.source_title || '',
        target_dir_name: rules.target_dir || '',
        rename_template: rules.rename_template || '',
        custom_dir: !!rules.target_dir,
        custom_rename: !!rules.rename_template,
        notify_only: !!sub.notify_only,
        sync_download_enabled: !!sub.sync_download_enabled,
        sync_download_dir: sub.sync_download_dir || '',
        metadata: sub.metadata || null,
        check_interval_minutes: Number(rules.check_interval_minutes || (this.settings && this.settings.subscription_check_interval_minutes) || 60),
        include_keywords_text: (rules.include_keywords || []).join(', '),
        exclude_keywords_text: (rules.exclude_keywords || []).join(', ') || this.defaultExcludeKeywords(),
        match_regex: rules.match_regex || '',
        episode_regex: rules.episode_regex || '',
        source_search_keywords_text: (rules.source_search_keywords || []).join(', '),
        source_exclude_keywords_text: (rules.source_exclude_keywords || []).join(', '),
        source_prefer_keywords_text: (rules.source_prefer_keywords || []).join(', '),
        ignore_extensions: !!rules.ignore_extensions,
        rename_regex: rules.rename_regex || '',
        rename_replacement: rules.rename_replacement || '',
        only_latest: !!rules.only_latest,
        skip_existing_transferred: rules.skip_existing_transferred !== false,
        duplicate_episode_strategy: rules.duplicate_episode_strategy || 'highest_quality',
        conflict_strategy: rules.conflict_strategy || 'skip',
        auto_create_target_dir: rules.auto_create_target_dir !== false,
        start_episode_number: sub.start_episode_number || '',
        continue_from_current_episode: sub.media_type !== 'movie' && Number(sub.current_episode_number || 0) > 0,
        finish_after_episode: rules.finish_after_episode || '',
        rule_preset_id: sub.rule_preset_id || '',
        preview_samples: ((sub.last_probe && sub.last_probe.files) || []).map(file => this.previewFileDisplayPath(file)).join('\n'),
        preview_files: ((sub.last_probe && sub.last_probe.files) || []).map(file => ({
          name: file.name || '', fid: file.file_key || '', is_dir: false,
          size: Number(file.size || 0), parent_path: file.parent_path || '', updated_at: file.updated_at || null
        })),
        preview_use_source_probe: true
      };
      this.showSubscriptionDialog = true;
      this.metadataResults = [];
      this.resetSubscriptionSeasons();
      this.subscriptionQualityConfirmed = true;
      // 已有分享链接：自动探测有哪些季度，供用户勾选。
      this.detectSubscriptionSeasons();
      this.previewSubscriptionRename(true);
    },

    formatTime(timestamp) {
      return mediaFormatters.formatDateTime(timestamp);
    },

    normalizeSeason(value) {
      const parsed = this.parseSeasonSpec(value);
      return parsed.start;
    },

    // 本地极薄回退；权威实现在 Rust /api/utils/parse-season
    parseSeasonSpec(value) {
      const raw = String(value == null ? '' : value).trim();
      if (!raw) return {start: 1, end: null, label: '1', season_spec: '1', multi_season: false};
      const range = raw.match(/^(\d{1,2})\s*[-~～到至]\s*(\d{1,2})$/);
      if (range) {
        let start = Math.max(1, Math.min(99, Number(range[1]) || 1));
        let end = Math.max(1, Math.min(99, Number(range[2]) || start));
        if (end < start) [start, end] = [end, start];
        return end > start
          ? {start, end, label: `${start}-${end}`, season_spec: `${start}-${end}`, multi_season: true, seasons: Array.from({length: end - start + 1}, (_, index) => start + index)}
          : {start, end: null, label: String(start), season_spec: String(start), multi_season: false, seasons: [start]};
      }
      // 逗号集合（含跳季）：'1,3' / '1, 3-5'；连续集合折叠为区间语义
      const parts = raw.split(/[,，\s]+/).filter(Boolean);
      if (parts.length > 1) {
        const seasons = new Set();
        for (const part of parts) {
          const subRange = part.match(/^(\d{1,2})\s*[-~～到至]\s*(\d{1,2})$/);
          if (subRange) {
            let a = Math.max(1, Math.min(99, Number(subRange[1]) || 1));
            let b = Math.max(1, Math.min(99, Number(subRange[2]) || 1));
            if (b < a) [a, b] = [b, a];
            for (let value = a; value <= b; value += 1) seasons.add(value);
          } else {
            seasons.add(Math.max(1, Math.min(99, Math.floor(Number(part) || 1))));
          }
        }
        const values = [...seasons].sort((a, b) => a - b);
        if (values.length > 1) {
          const start = values[0];
          const end = values[values.length - 1];
          const contiguous = values.length === end - start + 1;
          return contiguous
            ? {start, end, label: `${start}-${end}`, season_spec: `${start}-${end}`, multi_season: true, seasons: values}
            : {start, end, label: values.join(','), season_spec: values.join(','), multi_season: true, seasons: values};
        }
      }
      const single = Math.max(1, Math.min(99, Math.floor(Number(raw) || 1)));
      return {start: single, end: null, label: String(single), season_spec: String(single), multi_season: false, seasons: [single]};
    },

    async parseSeasonRemote(value) {
      const raw = String(value == null ? '' : value).trim();
      try {
        const data = await apiData('/api/utils/parse-season', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({season_spec: raw})
        });
        return {
          start: Number(data.season || 1),
          end: data.season_end == null ? null : Number(data.season_end),
          label: data.label || String(data.season || 1),
          season_spec: data.season_spec || raw || '1',
          multi_season: !!data.multi_season,
          seasons: Array.isArray(data.seasons) ? data.seasons.map(Number) : null,
          season_list: Array.isArray(data.season_list) && data.season_list.length
            ? data.season_list.map(Number)
            : null
        };
      } catch (_) {
        return this.parseSeasonSpec(raw);
      }
    },

    seasonPayload() {
      const parsed = this.parseSeasonSpec(this.newSubscription.season_input != null
        ? this.newSubscription.season_input
        : this.newSubscription.season);
      // 保持表单双向同步，避免只改一边
      this.newSubscription.season = parsed.start;
      this.newSubscription.season_end = parsed.end;
      this.newSubscription.season_input = parsed.season_spec || String(parsed.start);
      // 跳季集合从输入解析结果自足推导（'1,3' → [1,3]；连续/单季折叠为区间），
      // 不依赖异步的远端解析是否已回写。
      const seasons = Array.isArray(parsed.seasons) ? parsed.seasons : [];
      const contiguous = seasons.length > 0
        && (seasons.length === 1
          || (parsed.end != null && seasons.length === parsed.end - parsed.start + 1));
      const list = contiguous ? null : seasons;
      this.newSubscription.season_list = list;
      const payload = {
        season: parsed.start,
        season_end: parsed.end,
        season_spec: parsed.season_spec || (parsed.end ? `${parsed.start}-${parsed.end}` : String(parsed.start))
      };
      if (list) payload.season_list = list;
      return payload;
    },

    resetSubscriptionSeasons() {
      ++this.subscriptionSeasonsRequestId;
      this.subscriptionSeasonsRequestKey = '';
      this.subscriptionSeasonsDetecting = false;
      this.subscriptionSeasons = [];
      this.selectedSubscriptionSeasons = [];
      this.subscriptionSeasonsDetected = false;
      this.subscriptionSeasonsError = '';
      this.subscriptionSeasonsMessage = '';
      this.subscriptionSeasonsUnspecified = 0;
      this.subscriptionSeasonsInferred = false;
      this.subscriptionResourcesKey = '';
      this.subscriptionQualities = [];
      this.subscriptionMediaFiles = [];
      this.subscriptionProbePartial = false;
      this.subscriptionQualityConfirmed = false;
    },

    /// 探测当前分享链接里有哪些季度（后端复用检查链路的探测与口径）。
    async detectSubscriptionSeasons() {
      const url = String(this.newSubscription.url || '').trim();
      const password = String(this.newSubscription.password || '');
      if (!url) {
        this.resetSubscriptionSeasons();
        return;
      }
      const requestKey = JSON.stringify([url, password]);
      if (this.subscriptionSeasonsDetecting && this.subscriptionSeasonsRequestKey === requestKey) return;
      const requestId = ++this.subscriptionSeasonsRequestId;
      this.subscriptionSeasonsRequestKey = requestKey;
      this.subscriptionSeasonsDetecting = true;
      this.subscriptionSeasonsError = '';
      if (this.subscriptionResourcesKey !== requestKey) {
        this.subscriptionMediaFiles = [];
        this.subscriptionQualities = [];
        this.newSubscription.movie_file_key = '';
      }
      const isCurrent = () => requestId === this.subscriptionSeasonsRequestId
        && url === String(this.newSubscription.url || '').trim()
        && password === String(this.newSubscription.password || '');
      try {
        const data = await apiData('/api/subscriptions/seasons', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({
            url,
            password
          })
        });
        if (!isCurrent()) return;
        if (!data || data.ok === false) throw new Error(data && (data.probe_message || data.message) || '分享中没有可用视频资源');
        this.subscriptionSeasons = Array.isArray(data.seasons) ? data.seasons : [];
        this.subscriptionSeasonsDetected = true;
        this.subscriptionSeasonsMessage = String(data.message || '');
        this.subscriptionSeasonsUnspecified = Number(data.unspecified_file_count || 0);
        this.subscriptionSeasonsInferred = this.subscriptionSeasons.some(item => item && item.inferred);
        this.subscriptionResourcesKey = requestKey;
        this.subscriptionQualities = Array.isArray(data.qualities) ? data.qualities : [];
        this.subscriptionMediaFiles = Array.isArray(data.media_files) ? data.media_files : [];
        this.subscriptionProbePartial = !!data.partial;
        this.applyDefaultQualitySelection();
        this.applyDefaultSeasonSelection();
      } catch (error) {
        if (!isCurrent()) return;
        this.subscriptionSeasons = [];
        this.subscriptionSeasonsDetected = false;
        this.subscriptionSeasonsInferred = false;
        this.subscriptionQualities = [];
        this.subscriptionMediaFiles = [];
        this.subscriptionSeasonsError = this.apiErrorMessage(error, '季度探测失败');
      } finally {
        if (requestId === this.subscriptionSeasonsRequestId) {
          this.subscriptionSeasonsDetecting = false;
          this.subscriptionSeasonsRequestKey = '';
        }
      }
    },

    applyDefaultQualitySelection() {
      if (!this.subscriptionQualityConfirmed && !this.newSubscription.preferred_resolution && this.subscriptionQualities.length === 1) {
        this.newSubscription.preferred_resolution = this.subscriptionQualities[0].resolution;
        this.subscriptionQualityConfirmed = true;
      }
      const candidates = this.movieResourceCandidates;
      if (!candidates.some(file => file.file_key === this.newSubscription.movie_file_key)) {
        this.newSubscription.movie_file_key = candidates.length === 1 ? candidates[0].file_key : '';
      }
    },

    setSubscriptionQuality(resolution) {
      this.newSubscription.preferred_resolution = String(resolution || '');
      this.subscriptionQualityConfirmed = true;
      this.applyDefaultQualitySelection();
      this.renamePreview = null;
    },

    get movieResourceCandidates() {
      const resolution = this.newSubscription.preferred_resolution;
      return this.subscriptionMediaFiles.filter(file => file.file_key && (!resolution || file.resolution === resolution));
    },

    get selectedMovieResource() {
      return this.movieResourceCandidates.find(file => file.file_key === this.newSubscription.movie_file_key) || null;
    },

    mediaQualitySize(value) {
      return mediaFormatters.formatBytes ? mediaFormatters.formatBytes(value) : (Number(value) > 0 ? `${value} B` : '大小未知');
    },

    subscriptionQualityLabel(resolution = this.newSubscription.preferred_resolution) {
      const labels = {'4320p': '8K', '2160p': '4K / 2160P', '1440p': '2K / 1440P', '1080p': '1080P', '720p': '720P', '480p': '标清', unknown: '未标注画质'};
      return labels[resolution] || '按规则自动选择';
    },

    async validateSubscriptionResourceSelection() {
      if (this.subscriptionSeasonsDetecting) {
        this.showNotification('info', '正在嗅探资源，请稍等完成后再保存');
        return false;
      }
      const movie = this.newSubscription.media_type === 'movie' && !this.subscriptionEditingId;
      const key = JSON.stringify([String(this.newSubscription.url || '').trim(), String(this.newSubscription.password || '')]);
      if (movie && this.subscriptionResourcesKey !== key) await this.detectSubscriptionSeasons();
      if (this.subscriptionQualities.length > 1 && !this.subscriptionQualityConfirmed) {
        this.subscriptionDialogTab = 'content';
        this.showNotification('info', '发现多个画质方案，请先选择要保存或追更的画质');
        return false;
      }
      if (movie && !this.selectedMovieResource) {
        this.subscriptionDialogTab = 'content';
        this.showNotification('error', this.subscriptionSeasonsError || '请先嗅探并选择一个电影正片版本');
        return false;
      }
      return true;
    },

    /// 预勾选当前订阅覆盖的季度：编辑时已存跳季集合精确回填；
    /// 否则按 season..season_end 区间覆盖预勾选。
    applyDefaultSeasonSelection() {
      const storedList = Array.isArray(this.newSubscription.season_list)
        ? this.newSubscription.season_list.filter(value => Number(value) > 0).map(Number)
        : null;
      if (storedList && storedList.length) {
        this.selectedSubscriptionSeasons = this.subscriptionSeasons
          .map(item => item.season)
          .filter(season => storedList.includes(season))
          .sort((a, b) => a - b);
        return;
      }
      const start = this.normalizeSeason(this.newSubscription.season);
      const end = this.newSubscription.season_end != null
        ? this.normalizeSeason(this.newSubscription.season_end)
        : start;
      this.selectedSubscriptionSeasons = this.subscriptionSeasons
        .map(item => item.season)
        .filter(season => season >= start && season <= end)
        .sort((a, b) => a - b);
    },

    /// 勾选/取消一个季度（集合语义，可跳季：S1+S3 不会带上 S2）。
    /// 勾选结果回写 season_input（`1` / `1-4` / `1,3`）与 season_list。
    toggleSubscriptionSeason(season) {
      const selected = new Set(this.selectedSubscriptionSeasons);
      if (selected.has(season)) {
        selected.delete(season);
      } else {
        selected.add(season);
      }
      if (selected.size === 0) {
        // 全部取消时保留原手填值，交给用户手动决定。
        this.selectedSubscriptionSeasons = [];
        return;
      }
      this.selectedSubscriptionSeasons = [...selected].sort((a, b) => a - b);
      this.syncSeasonSelectionToInput();
    },

    syncSeasonSelectionToInput() {
      const values = [...this.selectedSubscriptionSeasons].sort((a, b) => a - b);
      if (!values.length) return;
      const start = values[0];
      const end = values[values.length - 1];
      this.newSubscription.season = start;
      this.newSubscription.season_end = end > start ? end : null;
      // 非连续集合（跳季）显式保存 season_list；连续集合折叠为区间。
      const contiguous = values.length === 1 || values.length === end - start + 1;
      this.newSubscription.season_list = contiguous ? null : values;
      this.newSubscription.season_input = contiguous
        ? (end > start ? `${start}-${end}` : String(start))
        : values.join(',');
    },

    async syncSeasonInputFromRemote() {
      const raw = this.newSubscription.season_input != null
        ? this.newSubscription.season_input
        : this.newSubscription.season;
      const parsed = await this.parseSeasonRemote(raw);
      this.newSubscription.season = parsed.start;
      this.newSubscription.season_end = parsed.end;
      this.newSubscription.season_input = parsed.season_spec || String(parsed.start);
      // 逗号跳季输入（'1,3'）显式保存集合；连续/单季折叠为区间。
      this.newSubscription.season_list = parsed.season_list || null;
      if (Array.isArray(this.selectedSubscriptionSeasons) && parsed.seasons) {
        this.selectedSubscriptionSeasons = parsed.seasons.filter(season =>
          parsed.season_list ? parsed.season_list.includes(season) : true
        );
      }
      return parsed;
    },

    isMultiSeasonSpec(value = this.newSubscription.season_input != null ? this.newSubscription.season_input : this.newSubscription.season) {
      const parsed = this.parseSeasonSpec(value);
      return !!(parsed.end && parsed.end > parsed.start);
    },

    normalizeStartEpisode(value) {
      const episode = Number(value);
      return Number.isFinite(episode) && episode > 0 ? Math.floor(episode) : 0;
    },

    subscriptionWizardStepIndex(tabId = this.subscriptionDialogTab) {
      const index = this.subscriptionWizardSteps.findIndex(step => step.id === tabId);
      return index >= 0 ? index : 0;
    },

    subscriptionWizardStepClass(step, index) {
      const current = this.subscriptionWizardStepIndex();
      if (index < current) return 'bg-success/20 text-success border-success/30';
      if (index === current) return 'bg-primary/20 text-primary border-primary/40';
      return 'bg-app text-muted border-border';
    },

    canGoPreviousSubscriptionStep() {
      return this.subscriptionWizardStepIndex() > 0;
    },

    canGoNextSubscriptionStep() {
      return this.subscriptionWizardStepIndex() < this.subscriptionWizardSteps.length - 1;
    },

    scrollSubscriptionDialogToTop() {
      if (typeof document === 'undefined' || typeof document.querySelector !== 'function') return;
      const dialog = document.querySelector('[data-media-editor]');
      if (dialog) dialog.scrollTop = 0;
    },

    previousSubscriptionStep() {
      const index = this.subscriptionWizardStepIndex();
      if (index <= 0) return;
      this.subscriptionDialogTab = this.subscriptionWizardSteps[index - 1].id;
      this.scrollSubscriptionDialogToTop();
    },

    async nextSubscriptionStep() {
      const index = this.subscriptionWizardStepIndex();
      if (index >= this.subscriptionWizardSteps.length - 1) return;
      if (this.subscriptionDialogTab === 'content' && !await this.validateSubscriptionResourceSelection()) return;
      this.subscriptionDialogTab = this.subscriptionWizardSteps[index + 1].id;
      this.scrollSubscriptionDialogToTop();
      if (this.subscriptionDialogTab === 'rename' && !this.renamePreview && this.newSubscription.preview_samples) {
        this.previewSubscriptionRename(true);
      }
    },

    subscriptionStartEpisodePayload() {
      if (this.newSubscription.media_type === 'movie') return 0;
      return this.normalizeStartEpisode(this.newSubscription.start_episode_number);
    },

    subscriptionSourceChanged() {
      if (!this.subscriptionEditingId) return false;
      return String(this.newSubscription.url || '') !== String(this.newSubscription.original_url || '')
        || String(this.newSubscription.password || '') !== String(this.newSubscription.original_password || '');
    },

    sourceChangeNextStartEpisode() {
      const current = Math.max(0, Number(this.newSubscription.original_current_episode || 0));
      if (!this.newSubscription.keep_progress_on_source_change) return 0;
      if (this.newSubscription.media_type !== 'movie' && this.newSubscription.continue_from_current_episode && current > 0) {
        return current + 1;
      }
      return this.normalizeStartEpisode(this.newSubscription.start_episode_number || this.newSubscription.original_start_episode_number);
    },

    sourceChangeStats() {
      return [
        {label: '当前进度', value: this.newSubscription.original_current_episode ? `第 ${this.newSubscription.original_current_episode} 集` : '-'},
        {label: '保存后起始', value: this.sourceChangeNextStartEpisode() ? `第 ${this.sourceChangeNextStartEpisode()} 集` : '不限制'},
        {label: '已知集数', value: String(this.newSubscription.original_known_episode_count || 0)},
        {label: '已转存', value: String(this.newSubscription.original_transferred_count || 0)}
      ];
    },

    sourceChangeSummary() {
      const current = Math.max(0, Number(this.newSubscription.original_current_episode || 0));
      if (!this.newSubscription.keep_progress_on_source_change) return '清空追更记录后按新资源重新识别。';
      if (this.newSubscription.media_type !== 'movie' && this.newSubscription.continue_from_current_episode && current > 0) {
        return `保留记录，并从第 ${current + 1} 集继续追更。`;
      }
      return '保留已知文件、已知集数和已转存记录。';
    },

    mediaTypeLabel(type) {
      const labels = {movie: '电影', series: '连续剧', anime: '动画'};
      const custom = this.customCategoryByType(type);
      if (custom) return custom.name || '自定义类别';
      if (String(type || '').startsWith('custom_')) return '自定义类别';
      return labels[type] || type || '-';
    },

    customCategoryMediaType(category) {
      return category && category.id ? `custom_${category.id}` : '';
    },

    customCategoryByType(type) {
      if (!type || !String(type).startsWith('custom_')) return null;
      const id = String(type).slice('custom_'.length);
      return (this.settings.custom_categories || []).find(category => category.id === id) || null;
    },

    generateCustomCategoryId() {
      if (window.crypto && window.crypto.randomUUID) {
        return window.crypto.randomUUID().replace(/-/g, '').slice(0, 12);
      }
      return `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 8)}`;
    },

    normalizeCustomCategories() {
      const usedIds = new Set();
      this.settings.custom_categories = (Array.isArray(this.settings.custom_categories) ? this.settings.custom_categories : [])
        .map(category => {
          const item = category && typeof category === 'object' ? category : {};
          let id = String(item.id || '').trim();
          if (!id || usedIds.has(id)) id = this.generateCustomCategoryId();
          usedIds.add(id);
          return {
            id,
            name: String(item.name || ''),
            dir: String(item.dir || ''),
            aria2_dir: String(item.aria2_dir || '')
          };
        });
    },

    addCustomCategory() {
      if (!Array.isArray(this.settings.custom_categories)) {
        this.settings.custom_categories = [];
      }
      this.settings.custom_categories.push({
        id: this.generateCustomCategoryId(),
        name: '',
        dir: '',
        aria2_dir: ''
      });
    },

    removeCustomCategory(index) {
      if (!Array.isArray(this.settings.custom_categories)) return;
      const removed = this.settings.custom_categories[index];
      this.settings.custom_categories.splice(index, 1);
      if (removed && this.newSubscription.media_type === this.customCategoryMediaType(removed)) {
        this.setSubscriptionMediaType('series');
      }
    },

    setSubscriptionMediaType(type) {
      const previous = this.newSubscription.media_type;
      if (!this.subscriptionEditingId && previous !== 'movie' && type === 'movie') {
        this.subscriptionSeriesMode = this.subscriptionMode;
        this.subscriptionSeriesSyncDownload = !!this.newSubscription.sync_download_enabled;
        this.newSubscription.sync_download_enabled = !!(this.settings && this.settings.aria2_rpc_url);
      }
      this.newSubscription.media_type = type || 'series';
      if (!this.subscriptionEditingId && previous === 'movie' && type !== 'movie') {
        this.subscriptionMode = this.subscriptionSeriesMode;
        this.newSubscription.sync_download_enabled = this.subscriptionSeriesSyncDownload;
      }
      this.updateSubscriptionDefaults();
      this.applyDefaultQualitySelection();
    },

    defaultRulePresets() {
      return [
        {id: 'standard_tv', name: '标准剧集', description: 'S01E01 风格，适合电视剧和动画', media_type: 'series', rules: {...this.emptyTransferRules(), rename_template: '{title}.S{season}E{episode}.{ext}'}},
        {id: 'episode_only', name: '仅集数', description: '生成 01.mp4 / 02.mkv，适合短目录', media_type: 'series', rules: {...this.emptyTransferRules(), rename_template: '{episode}.{ext}'}},
        {id: 'original_keep', name: '保留原名', description: '尽量不改文件名，只做过滤和去重', media_type: 'series', rules: {...this.emptyTransferRules(), rename_template: '{original}.{ext}', duplicate_episode_strategy: 'latest_upload'}},
        {id: 'movie_title', name: '电影标题', description: '电影直接使用标题和扩展名', media_type: 'movie', rules: {...this.emptyTransferRules(), rename_template: '{title}.{ext}', duplicate_episode_strategy: 'largest_size', exclude_keywords: [...this.splitRuleWords(this.defaultExcludeKeywords()), 'sample']}}
      ];
    },

    emptyTransferRules() {
      return {
        target_dir: '',
        auto_create_target_dir: true,
        skip_existing_transferred: true,
        duplicate_episode_strategy: 'highest_quality',
        preferred_resolution: '',
      conflict_strategy: 'skip',
        include_keywords: [],
        exclude_keywords: this.splitRuleWords(this.defaultExcludeKeywords()),
        match_regex: '',
      episode_regex: '',
      source_search_keywords_text: '',
      source_exclude_keywords_text: '',
      source_prefer_keywords_text: '',
        ignore_extensions: false,
        rename_regex: '',
        rename_replacement: '',
        rename_template: '',
        only_latest: false,
        notify_on_update: true,
        notify_on_invalid: true,
        check_interval_minutes: Number(this.settings.subscription_check_interval_minutes || 60),
        check_weekdays: [],
        finish_after_episode: null
      };
    },

    normalizeRulePreset(preset) {
      const raw = preset && typeof preset === 'object' ? preset : {};
      const legacyRules = {
        ...this.emptyTransferRules(),
        rename_template: String(raw.template || ''),
        exclude_keywords: this.splitRuleWords(raw.exclude || this.defaultExcludeKeywords()),
        duplicate_episode_strategy: raw.duplicate || 'highest_quality'
      };
      const rules = raw.rules && typeof raw.rules === 'object'
        ? {...this.emptyTransferRules(), ...raw.rules}
        : legacyRules;
      return {
        id: String(raw.id || this.generateCustomCategoryId()),
        name: String(raw.name || '未命名规则'),
        description: String(raw.description || ''),
        media_type: String(raw.media_type || ''),
        rules
      };
    },

    ruleWordsText(words) {
      return Array.isArray(words) ? words.join(', ') : '';
    },

    rulePresetById(id) {
      return this.rulePresets.find(item => item.id === id) || null;
    },

    applyRulePresetToSubscription(id) {
      const preset = this.rulePresetById(id);
      if (!preset) return;
      this.newSubscription.rule_preset_id = preset.id;
      this.applyRulesToSubscription(preset.rules);
      if (preset.media_type) {
        this.setSubscriptionMediaType(preset.media_type);
      }
      this.updateSubscriptionDefaults();
      this.previewSubscriptionRename(true);
      this.showNotification('success', `已应用规则：${preset.name}`);
    },

    applyRulesToSubscription(rules) {
      const next = {...this.emptyTransferRules(), ...(rules || {})};
      this.newSubscription.custom_rename = true;
      this.newSubscription.rename_template = next.rename_template || '';
      this.newSubscription.include_keywords_text = this.ruleWordsText(next.include_keywords);
      this.newSubscription.exclude_keywords_text = this.ruleWordsText(next.exclude_keywords);
      this.newSubscription.match_regex = next.match_regex || '';
      this.newSubscription.episode_regex = next.episode_regex || '';
      this.newSubscription.source_search_keywords_text = (next.source_search_keywords || []).join(', ');
      this.newSubscription.source_exclude_keywords_text = (next.source_exclude_keywords || []).join(', ');
      this.newSubscription.source_prefer_keywords_text = (next.source_prefer_keywords || []).join(', ');
      this.newSubscription.ignore_extensions = !!next.ignore_extensions;
      this.newSubscription.rename_regex = next.rename_regex || '';
      this.newSubscription.rename_replacement = next.rename_replacement || '';
      this.newSubscription.only_latest = !!next.only_latest;
      this.newSubscription.skip_existing_transferred = next.skip_existing_transferred !== false;
      this.newSubscription.duplicate_episode_strategy = next.duplicate_episode_strategy || 'highest_quality';
      this.newSubscription.conflict_strategy = next.conflict_strategy || 'skip';
      this.newSubscription.auto_create_target_dir = next.auto_create_target_dir !== false;
      this.newSubscription.finish_after_episode = next.finish_after_episode || '';
    },

    applyRulePresetToRuleCenter(id) {
      const preset = this.rulePresetById(id);
      if (!preset) return;
      const rules = {...this.emptyTransferRules(), ...preset.rules};
      this.ruleCenter.preset_id = preset.id;
      this.ruleCenter.preset_name = preset.name;
      this.ruleCenter.preset_description = preset.description;
      this.ruleCenter.rename_template = rules.rename_template || '';
      this.ruleCenter.include_keywords_text = this.ruleWordsText(rules.include_keywords);
      this.ruleCenter.exclude_keywords_text = this.ruleWordsText(rules.exclude_keywords);
      this.ruleCenter.match_regex = rules.match_regex || '';
      this.ruleCenter.episode_regex = rules.episode_regex || '';
      this.ruleCenter.source_search_keywords_text = (rules.source_search_keywords || []).join(', ');
      this.ruleCenter.source_exclude_keywords_text = (rules.source_exclude_keywords || []).join(', ');
      this.ruleCenter.source_prefer_keywords_text = (rules.source_prefer_keywords || []).join(', ');
      this.ruleCenter.rename_regex = rules.rename_regex || '';
      this.ruleCenter.rename_replacement = rules.rename_replacement || '';
      this.ruleCenter.ignore_extensions = !!rules.ignore_extensions;
      this.ruleCenter.only_latest = !!rules.only_latest;
      this.ruleCenter.skip_existing_transferred = rules.skip_existing_transferred !== false;
      this.ruleCenter.duplicate_episode_strategy = rules.duplicate_episode_strategy || 'highest_quality';
      this.ruleCenter.conflict_strategy = rules.conflict_strategy || 'skip';
      this.ruleCenter.finish_after_episode = rules.finish_after_episode || '';
      if (preset.media_type) {
        this.ruleCenter.media_type = preset.media_type;
      }
      if (this.ruleCenter.media_type === 'movie') {
        this.ruleCenter.title = '示例电影';
      } else {
        this.ruleCenter.title = '示例剧集';
      }
      this.previewRuleCenter(true);
      this.showNotification('success', `已载入规则：${preset.name}`);
    },

    async saveRuleCenterPreset() {
      const name = String(this.ruleCenter.preset_name || '').trim();
      if (!name) {
        this.showNotification('warning', '请填写预设名称');
        return;
      }
      const id = String(this.ruleCenter.preset_id || '').trim() || this.generateCustomCategoryId();
      const preset = {
        id,
        name,
        description: String(this.ruleCenter.preset_description || '').trim(),
        media_type: this.ruleCenter.media_type || 'series',
        rules: this.ruleCenterRules()
      };
      const presets = this.rulePresets.filter(item => item.id !== id);
      presets.unshift(preset);
      this.settings.rule_presets = presets;
      this.ruleCenter.preset_id = id;
      await this.saveSettings();
    },

    async deleteRulePreset(id) {
      if (!id || !await this.requestDangerConfirmation({title:'删除规则预设', message:'该预设将被永久删除。'})) return;
      this.settings.rule_presets = this.rulePresets.filter(item => item.id !== id);
      if (this.ruleCenter.preset_id === id) {
        this.ruleCenter.preset_id = '';
        this.ruleCenter.preset_name = '';
        this.ruleCenter.preset_description = '';
      }
      await this.saveSettings();
    },

    useRuleCenterAsDefaultTemplate() {
      const template = String(this.ruleCenter.rename_template || '').trim();
      if (!template) {
        this.showNotification('warning', '请先填写重命名模板');
        return;
      }
      this.settings.default_rename_template = template;
      this.showNotification('success', '已写入默认重命名模板，保存设置后生效');
    },

    defaultRenameTemplateLabel() {
      const template = String(this.settings.default_rename_template || '').trim();
      return template || '内置默认：{title}.S{season}E{episode}.{ext}';
    },

    ruleCenterRules() {
      const finish = this.normalizeStartEpisode(this.ruleCenter.finish_after_episode);
      return {
        target_dir: '',
        include_keywords: this.splitRuleWords(this.ruleCenter.include_keywords_text),
        exclude_keywords: this.splitRuleWords(this.ruleCenter.exclude_keywords_text),
        match_regex: this.ruleCenter.match_regex.trim(),
        episode_regex: this.ruleCenter.episode_regex.trim(),
        source_search_keywords: this.splitRuleWords(this.ruleCenter.source_search_keywords_text),
        source_exclude_keywords: this.splitRuleWords(this.ruleCenter.source_exclude_keywords_text),
        source_prefer_keywords: this.splitRuleWords(this.ruleCenter.source_prefer_keywords_text),
        ignore_extensions: !!this.ruleCenter.ignore_extensions,
        rename_regex: this.ruleCenter.rename_regex.trim(),
        rename_replacement: this.ruleCenter.rename_replacement,
        skip_existing_transferred: !!this.ruleCenter.skip_existing_transferred,
        auto_create_target_dir: true,
        rename_template: String(this.ruleCenter.rename_template || '').trim(),
        only_latest: !!this.ruleCenter.only_latest,
        duplicate_episode_strategy: this.ruleCenter.duplicate_episode_strategy || 'highest_quality',
        conflict_strategy: this.ruleCenter.conflict_strategy || 'skip',
        notify_on_update: true,
        notify_on_invalid: true,
        check_interval_minutes: Number(this.settings.subscription_check_interval_minutes || 60),
        finish_after_episode: finish > 0 ? finish : null
      };
    },

    ruleCenterSampleFiles() {
      return String(this.ruleCenter.samples || '')
        .split('\n')
        .map(name => name.trim())
        .filter(Boolean)
        .map(name => ({name, is_dir: false}));
    },

    async previewRuleCenter(silent = false) {
      this.ruleCenterPreviewLoading = true;
      this.ruleCenterPreviewError = '';
      try {
        const response = await apiFetch('/api/subscriptions/rename-preview', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({
            title: this.ruleCenter.title || '示例',
            url: 'https://pan.quark.cn/s/preview',
            password: '',
            media_type: this.ruleCenter.media_type,
            season: this.normalizeSeason(this.ruleCenter.season),
            start_episode_number: 0,
            rules: this.ruleCenterRules(),
            sample_files: this.ruleCenterSampleFiles()
          })
        });
        const result = await response.json().catch(() => ({}));
        if (response.ok && result.data) {
          this.ruleCenterPreview = result.data;
        } else {
          this.ruleCenterPreview = null;
          this.ruleCenterPreviewError = result.message || '预览失败';
          if (!silent) this.showNotification('error', this.ruleCenterPreviewError);
        }
      } catch (error) {
        this.ruleCenterPreview = null;
        this.ruleCenterPreviewError = this.apiErrorMessage(error, '预览失败');
        if (!silent) this.showNotification('error', this.ruleCenterPreviewError);
      } finally {
        this.ruleCenterPreviewLoading = false;
      }
    },

    cloudTypeLabel(type) {
      return type === 'quark' || type === '夸克' ? '夸克网盘' : (type || '-');
    },

    subscriptionPoster(sub) {
      const poster = (sub && sub.metadata && sub.metadata.poster_url) || '';
      return typeof this.remoteImageUrl === 'function' ? this.remoteImageUrl(poster) : poster;
    },

    subscriptionDisplayTitle(sub) {
      return (sub && sub.metadata && sub.metadata.title) || (sub && sub.title) || '未命名';
    },

    subscriptionSourceLabel(sub) {
      if (!sub) return '';
      const displayTitle = this.subscriptionDisplayTitle(sub);
      const sourceTitle = sub.source_title || sub.title || '';
      if (!sourceTitle || sourceTitle === displayTitle) return '';
      return sourceTitle;
    },

    subscriptionRatingLabel(sub) {
      const rating = sub && sub.metadata ? sub.metadata.vote_average : null;
      if (rating === 0 || rating) return `TMDB ${Number(rating).toFixed(1)}`;
      return 'TMDB -';
    },

    subscriptionSeasonLabel(sub) {
      if (!sub) return '第 1 季';
      if (sub.season_label) return sub.season_label;
      // Detail responses contain the raw subscription, without list display fields.
      const seasons = Array.isArray(sub.season_list)
        ? [...new Set(sub.season_list.map(Number).filter(value => Number.isInteger(value) && value > 0))]
        : [];
      if (seasons.length) return `第 ${this.parseSeasonSpec(seasons.join(',')).label} 季`;
      const start = this.normalizeSeason(sub.season);
      const end = sub.season_end != null ? this.normalizeSeason(sub.season_end) : start;
      return end > start ? `第 ${start}-${end} 季` : `第 ${start} 季`;
    },

    subscriptionProgressLabel(sub) {
      if (sub && sub.progress_label) return sub.progress_label;
      const current = Math.max(0, Number((sub && sub.current_episode_number) || 0));
      const total = Number((sub && sub.total_episode_number) || (sub && sub.rules && sub.rules.finish_after_episode) || 0);
      return total > 0 ? `${current}/${total} 集` : `${current}/- 集`;
    },

    subscriptionProgressPercent(sub) {
      if (sub && Number.isFinite(Number(sub.progress_percent))) {
        return Math.max(0, Math.min(100, Number(sub.progress_percent)));
      }
      const current = Math.max(0, Number((sub && sub.current_episode_number) || 0));
      const total = Number((sub && sub.total_episode_number) || (sub && sub.rules && sub.rules.finish_after_episode) || 0);
      if (total <= 0) return 0;
      return Math.max(0, Math.min(100, (current / total) * 100));
    },

    lastCheckMetric(key) {
      return (this.lastCheckResult && this.lastCheckResult.details && this.lastCheckResult.details[key]) || 0;
    },

    checkDetailItems() {
      const items = (this.lastCheckResult && this.lastCheckResult.details && this.lastCheckResult.details.items) || [];
      return items.slice(0, 80);
    },

    checkActionLabel(action) {
      return {new: '新增', known: '已知', skip: '跳过'}[action] || action || '-';
    },

    subscriptionStatusKey(subOrStatus) {
      if (subOrStatus && typeof subOrStatus === 'object') {
        if (subOrStatus.status_key) return subOrStatus.status_key;
        if (subOrStatus.status === 'invalid' || subOrStatus.invalid_since) return 'invalid';
        // Completion is persisted by the backend from discovered/transfer/download evidence.
        // Do not reclassify it from the display progress: transfer completion can be
        // authoritative even when current_episode_number has not caught up yet.
        if (subOrStatus.status === 'completed' || subOrStatus.completed) return 'completed';
        return 'active';
      }
      if (subOrStatus === 'invalid' || subOrStatus === 'completed') return subOrStatus;
      return 'active';
    },

    subscriptionStatusLabel(subOrStatus) {
      if (subOrStatus && typeof subOrStatus === 'object' && subOrStatus.status_label) {
        return subOrStatus.status_label;
      }
      const labels = subOrStatus && subOrStatus.media_type === 'movie'
        ? {active: '待保存', completed: '已保存', invalid: '已失效'}
        : {active: '追更中', completed: '已完结', invalid: '已失效'};
      return labels[this.subscriptionStatusKey(subOrStatus)] || '-';
    },

    subscriptionStatusBadgeClass(subOrStatus) {
      const status = this.subscriptionStatusKey(subOrStatus);
      if (status === 'active') return 'badge badge-primary';
      if (status === 'completed') return 'badge badge-success';
      if (status === 'invalid') return 'badge badge-danger';
      return 'badge badge-muted';
    },

    subscriptionStatusCount(status) {
      return this.subscriptions.filter(sub => this.subscriptionStatusKey(sub) === status).length;
    },

    setCheckInterval(minutes) {
      this.settings.subscription_check_interval_minutes = Number(minutes);
    },

    sanitizeCheckInterval() {
      const minutes = Number(this.settings.subscription_check_interval_minutes);
      this.settings.subscription_check_interval_minutes = Math.max(5, Math.floor(Number.isFinite(minutes) ? minutes : 60));
    },

    sanitizeQuarkSigninHour() {
      const hour = Number(this.settings.quark_signin_hour);
      this.settings.quark_signin_hour = Math.min(23, Math.max(0, Math.floor(Number.isFinite(hour) ? hour : 8)));
    },

    sanitizeSourceSwitchPolicy() {
      const clampNumber = (value, fallback, min, max) => {
        const number = Number(value);
        return Math.min(max, Math.max(min, Math.floor(Number.isFinite(number) ? number : fallback)));
      };
      this.settings.auto_source_switch_mode = this.settings.auto_source_switch_mode === 'apply' ? 'apply' : 'search_only';
      this.settings.source_switch_min_score = clampNumber(this.settings.source_switch_min_score, 70, 0, 100);
      this.settings.source_switch_min_score_delta = clampNumber(this.settings.source_switch_min_score_delta, 10, 0, 100);
      this.settings.source_switch_failure_threshold = clampNumber(this.settings.source_switch_failure_threshold, 2, 1, 20);
      this.settings.source_switch_cooldown_hours = clampNumber(this.settings.source_switch_cooldown_hours, 24, 1, 720);
    },

    checkIntervalLabel(minutes) {
      const raw = Number(minutes);
      const value = Math.max(5, Number.isFinite(raw) ? raw : 60);
      if (value < 60) return `${value}分钟`;
      const hours = Math.floor(value / 60);
      const rest = value % 60;
      return rest > 0 ? `${hours}小时${rest}分钟` : `${hours}小时`;
    },

    // 更新订阅默认值
    updateSubscriptionDefaults() {
      if (this.newSubscription.media_type === 'movie') {
        this.newSubscription.start_episode_number = '';
        if (!this.subscriptionEditingId) {
          this.subscriptionMode = 'once';
          this.newSubscription.notify_only = false;
          if (this.subscriptionDialogTab === 'rename') this.subscriptionDialogTab = 'content';
        }
      }
      if (!this.newSubscription.custom_dir) {
        this.newSubscription.target_dir_name = this.mediaFolderName();
      }
      if (!this.newSubscription.custom_rename) {
        this.newSubscription.rename_template = '';
      }
    },

    metadataSearchAvailable() {
      return this.settings.metadata_provider === 'tmdb' && (this.settings.tmdb_api_key || this.settings.tmdb_api_key_configured);
    },

    cancelMetadataSearch() {
      const previous = activeMetadataSearch;
      activeMetadataSearch = null;
      if (previous) previous.controller.abort();
      this.metadataSearching = false;
    },

    async searchMetadataForSubscription(silent = false) {
      const form = this.newSubscription;
      const query = form.title.trim();
      if (!this.metadataSearchAvailable() || !query) {
        this.cancelMetadataSearch();
        return;
      }
      const mediaType = form.media_type || 'series';
      const sourceTitle = form.source_title || '';
      const yearHint = Number(form.metadata_year_hint || 0);
      const key = JSON.stringify([query, mediaType, sourceTitle, yearHint]);
      if (activeMetadataSearch && activeMetadataSearch.form === form && activeMetadataSearch.key === key) {
        return activeMetadataSearch.promise;
      }
      this.cancelMetadataSearch();
      const request = {form, key, controller: new AbortController(), promise: null};
      activeMetadataSearch = request;
      this.metadataSearching = true;
      this.metadataResults = [];
      this.metadataSearchMessage = '';
      this.metadataSearchQueries = [];
      const dialogWasOpen = this.showSubscriptionDialog;
      const isCurrent = () => activeMetadataSearch === request && this.newSubscription === form
        && form.title.trim() === query && (form.media_type || 'series') === mediaType
        && (form.source_title || '') === sourceTitle && Number(form.metadata_year_hint || 0) === yearHint
        && (!dialogWasOpen || this.showSubscriptionDialog);
      request.promise = (async () => {
        try {
          const params = new URLSearchParams({query, media_type: mediaType});
          if (sourceTitle) params.set('source_title', sourceTitle);
          if (yearHint >= 1900) params.set('year', String(yearHint));
          const response = await apiFetch(`/api/metadata/search?${params.toString()}`, {signal: request.controller.signal});
          const data = await response.json();
          if (!isCurrent()) return;
          if (response.ok) {
            this.metadataResults = Array.isArray(data.data) ? data.data : [];
            this.metadataSearchQueries = Array.isArray(data.attempted_queries) ? data.attempted_queries.filter(value => typeof value === 'string') : [];
            this.metadataSearchMessage = data.message || (this.metadataResults.length ? '' : '未匹配到媒体元数据，可手动调整剧名后重试');
            if (this.metadataResults.length > 0 && !form.metadata) this.applyMetadata(this.metadataResults[0], true);
            if (!silent && this.metadataResults.length === 0) {
              this.showNotification('warning', this.metadataSearchMessage);
            } else if (!silent && this.metadataSearchQueries.length > 1 && this.metadataSearchMessage) {
              this.showNotification('success', this.metadataSearchMessage);
            }
          } else {
            this.metadataSearchMessage = data.message || '元数据匹配失败';
            if (!silent) this.showNotification('error', this.metadataSearchMessage);
          }
        } catch (error) {
          if (!isCurrent()) return;
          this.metadataSearchMessage = this.apiErrorMessage(error, '元数据匹配失败');
          if (!silent) this.showNotification('error', this.metadataSearchMessage);
        } finally {
          if (activeMetadataSearch === request) {
            activeMetadataSearch = null;
            this.metadataSearching = false;
          }
        }
      })();
      return request.promise;
    },

    applyMetadata(item, silent = false) {
      if (!item) return;
      this.newSubscription.metadata = item;
      this.newSubscription.title = item.title || this.newSubscription.title;
      if (['movie', 'series', 'anime'].includes(item.media_type)) {
        this.setSubscriptionMediaType(item.media_type);
      }
      this.updateSubscriptionDefaults();
      if (!silent) this.showNotification('success', '已应用媒体元数据');
    },

    isSelectedMetadata(item) {
      const selected = this.newSubscription.metadata;
      return selected && item && selected.provider === item.provider && selected.provider_id === item.provider_id;
    },

    selectedMetadataLabel() {
      const item = this.newSubscription.metadata;
      if (!item) return '可从 TMDB 匹配标题、类型、年份和海报';
      return `${item.provider.toUpperCase()} #${item.provider_id}`;
    },

    metadataSubtitle(item) {
      const parts = [];
      if (item.media_type) parts.push(this.mediaTypeLabel(item.media_type));
      if (item.release_date) parts.push(item.release_date.slice(0, 4));
      if (item.vote_average === 0 || item.vote_average) parts.push(`评分 ${Number(item.vote_average).toFixed(1)}`);
      if (item.number_of_episodes) parts.push(`${item.number_of_episodes} 集`);
      return parts.join(' · ') || item.provider.toUpperCase();
    },

    targetBaseDir(type = this.newSubscription.media_type) {
      const custom = this.customCategoryByType(type);
      if (custom) return custom.dir || '';
      return {
        'movie': this.settings.quark_save_movie_dir || '/NAS/电影',
        'series': this.settings.quark_save_series_dir || '/NAS/连续剧',
        'anime': this.settings.quark_save_anime_dir || '/NAS/动画'
      }[type] || '';
    },

    configuredDirectoryItems(includeRoot = false) {
      const items = includeRoot ? [{type: 'root', path: '/', name: '根目录'}] : [];
      items.push(
        {type: 'movie', path: this.settings.quark_save_movie_dir || '/NAS/电影', name: '电影'},
        {type: 'series', path: this.settings.quark_save_series_dir || '/NAS/连续剧', name: '连续剧'},
        {type: 'anime', path: this.settings.quark_save_anime_dir || '/NAS/动画', name: '动画'}
      );
      for (const category of this.settings.custom_categories || []) {
        items.push({
          type: this.customCategoryMediaType(category),
          path: category.dir || '',
          name: category.name || '自定义类别'
        });
      }
      return items;
    },

    configuredDirectoryByType(type, includeRoot = false) {
      return this.configuredDirectoryItems(includeRoot).find(item => item.type === type) || null;
    },

    aria2DirForMediaType(type = this.newSubscription.media_type) {
      const custom = this.customCategoryByType(type);
      if (custom) return custom.aria2_dir || '';
      return {
        'movie': this.settings.aria2_movie_dir || '',
        'series': this.settings.aria2_series_dir || '',
        'anime': this.settings.aria2_anime_dir || ''
      }[type] || '';
    },

    resolvedSubscriptionAria2Dir() {
      const type = this.newSubscription.media_type;
      const rawCustom = String(this.newSubscription.sync_download_dir || '').trim();
      const custom = rawCustom === '/' ? '/' : rawCustom.replace(/\/+$/, '');
      if (type === 'movie') {
        const root = String(this.aria2DirForMediaType(type) || '').trim();
        return custom || (root ? this.appendPath(root, this.mediaFolderName()) : '');
      }
      if (custom && this.hasSeasonSuffix(custom)) return custom;
      const base = custom || this.appendPath(this.aria2DirForMediaType(type), this.mediaFolderName());
      if (!base) return '';
      // 多季订阅由后端按每个文件识别出的季号分别提交，预览中明确标注
      // 这是动态目录，避免把起始季误解成所有文件都会落入的固定目录。
      const season = this.isMultiSeasonSpec() ? 'Season N（按文件识别）' : this.seasonFolderName();
      return this.appendPath(base, season);
    },

    metadataYear() {
      const date = this.newSubscription.metadata && this.newSubscription.metadata.release_date;
      if (!date || !/^\d{4}/.test(date)) return '';
      return date.slice(0, 4);
    },

    safePathSegment(value) {
      const segment = String(value || '')
        .replace(/[\\/]/g, ' ')
        .replace(/\s+/g, ' ')
        .trim();
      return segment || '未命名';
    },

    mediaFolderName() {
      const title = this.safePathSegment((this.newSubscription.metadata && this.newSubscription.metadata.title) || this.newSubscription.title || '未命名');
      const year = this.metadataYear();
      return year ? `${title} (${year})` : title;
    },

    seasonFolderName() {
      const parsed = this.parseSeasonSpec(this.newSubscription.season_input != null
        ? this.newSubscription.season_input
        : this.newSubscription.season);
      return `Season ${parsed.start}`;
    },

    appendPath(base, segment) {
      const cleanBase = String(base || '').trim().replace(/\/+$/, '');
      const cleanSegment = String(segment || '').trim().replace(/^\/+|\/+$/g, '');
      if (!cleanSegment) return cleanBase;
      if (!cleanBase || cleanBase === '/') return `/${cleanSegment}`;
      return `${cleanBase}/${cleanSegment}`;
    },

    hasSeasonSuffix(path) {
      const last = String(path || '').trim().replace(/\/+$/, '').split('/').pop() || '';
      return /^Season\s+\d+$/i.test(last.trim());
    },

    withSeasonFolder(path) {
      if (this.newSubscription.media_type === 'movie') return path;
      // 多季订阅只保存到剧名目录，转存时按文件季号自动建 Season N
      if (this.isMultiSeasonSpec()) {
        if (this.hasSeasonSuffix(path)) {
          const parts = String(path || '').replace(/\/+$/, '').split('/');
          parts.pop();
          return parts.join('/') || path;
        }
        return path;
      }
      if (this.hasSeasonSuffix(path)) return path;
      return this.appendPath(path, this.seasonFolderName());
    },

    // 获取默认目标目录
    getDefaultTargetDir() {
      const mediaDir = this.appendPath(this.targetBaseDir(), this.mediaFolderName());
      return this.withSeasonFolder(mediaDir);
    },

    // 获取默认重命名模板
    getDefaultRenameTemplate() {
      const title = this.newSubscription.title || '未命名';
      if (this.newSubscription.media_type === 'movie') return title;
      const configured = String(this.settings.default_rename_template || '').trim();
      if (configured) return configured;
      const season = this.normalizeSeason(this.newSubscription.season);
      return `${title}.S${String(season).padStart(2, '0')}E{}`;
    },

    splitRuleWords(value) {
      return String(value || '')
        .split(/[,\n]/)
        .map(item => item.trim())
        .filter(Boolean);
    },

    resolveSubscriptionTargetDir() {
      if (this.newSubscription.custom_dir) {
        const dirName = this.newSubscription.target_dir_name.trim() || this.mediaFolderName();
        const target = dirName.startsWith('/')
          ? dirName
          : this.appendPath(this.targetBaseDir(), dirName);
        return this.withSeasonFolder(target);
      }
      return this.getDefaultTargetDir();
    },

    resolveSubscriptionRenameTemplate() {
      return this.newSubscription.custom_rename
        ? this.newSubscription.rename_template.trim()
        : '';
    },

    buildSubscriptionRules() {
      const finish = Number(this.newSubscription.finish_after_episode || 0);
      return {
        target_dir: this.resolveSubscriptionTargetDir(),
        auto_create_target_dir: !!this.newSubscription.auto_create_target_dir,
        skip_existing_transferred: !!this.newSubscription.skip_existing_transferred,
        preferred_resolution: this.newSubscription.preferred_resolution || '',
        include_keywords: this.splitRuleWords(this.newSubscription.include_keywords_text),
        exclude_keywords: this.splitRuleWords(this.newSubscription.exclude_keywords_text),
        match_regex: this.newSubscription.match_regex.trim(),
        episode_regex: this.newSubscription.episode_regex.trim(),
        source_search_keywords: this.splitRuleWords(this.newSubscription.source_search_keywords_text),
        source_exclude_keywords: this.splitRuleWords(this.newSubscription.source_exclude_keywords_text),
        source_prefer_keywords: this.splitRuleWords(this.newSubscription.source_prefer_keywords_text),
        ignore_extensions: !!this.newSubscription.ignore_extensions,
        rename_regex: this.newSubscription.rename_regex.trim(),
        rename_replacement: this.newSubscription.rename_replacement,
        rename_template: this.resolveSubscriptionRenameTemplate(),
        only_latest: !!this.newSubscription.only_latest,
        duplicate_episode_strategy: this.newSubscription.duplicate_episode_strategy || 'highest_quality',
        conflict_strategy: this.newSubscription.conflict_strategy || 'skip',
        notify_on_update: true,
        notify_on_invalid: true,
        check_interval_minutes: Math.max(
          5,
          Number(this.newSubscription.check_interval_minutes || this.settings.subscription_check_interval_minutes || 60)
        ),
        finish_after_episode: finish > 0 ? finish : null
      };
    },

    ruleSummary(rules) {
      if (!rules) return '默认规则';
      const parts = [];
      if (rules.target_dir) parts.push(`目录 ${rules.target_dir}`);
      if (rules.match_regex) parts.push(`正则 ${rules.match_regex}`);
      if (rules.include_keywords && rules.include_keywords.length) parts.push(`包含 ${rules.include_keywords.join('/')}`);
      if (rules.exclude_keywords && rules.exclude_keywords.length) parts.push(`排除 ${rules.exclude_keywords.slice(0, 4).join('/')}`);
      if (rules.rename_template) parts.push(`模板 ${rules.rename_template}`);
      if (rules.rename_regex) parts.push(`替换 ${rules.rename_regex}→${rules.rename_replacement || ''}`);
      if (rules.only_latest) parts.push('仅最新');
      if (rules.skip_existing_transferred !== false) parts.push('跳过已转存');
      const duplicateStrategy = rules.duplicate_episode_strategy || 'highest_quality';
      if (duplicateStrategy === 'latest_upload') parts.push('同集保留最新上传');
      else if (duplicateStrategy === 'largest_size') parts.push('同集保留最大文件');
      else if (duplicateStrategy === 'first') parts.push('同集保留最先出现');
      return parts.length ? parts.join('；') : '默认规则';
    },

    previewSampleFiles() {
      if (Array.isArray(this.newSubscription.preview_files) && this.newSubscription.preview_files.length) {
        return this.newSubscription.preview_files;
      }
      return String(this.newSubscription.preview_samples || '')
        .split('\n')
        .map(name => name.trim())
        .filter(Boolean)
        .map(name => ({name, is_dir: false}));
    },

    visibleRenamePreviewItems() {
      const items = (this.renamePreview && this.renamePreview.items) || [];
      return this.renamePreviewScope === 'all'
        ? items.filter(item => item.skip_reason !== '目录暂不规划转存')
        : items.filter(item => item.action === 'transfer');
    },

    renamePreviewSourceLabel(item) {
      return this.previewFileDisplayPath({name: item.source_name, parent_path: item.source_parent_path});
    },

    renamePreviewItemSeason(item) {
      const direct = Number(item && item.season);
      if (Number.isFinite(direct) && direct > 0) return Math.floor(direct);
      const target = String((item && item.target_dir) || '');
      const targetMatch = target.match(/Season\s+(\d{1,2})\b/i);
      if (targetMatch) return Number(targetMatch[1]);
      const source = this.renamePreviewSourceLabel(item);
      const sourceMatch = source.match(/(?:^|[^\d])S(\d{1,2})E\d/i)
        || source.match(/Season\s+(\d{1,2})\b/i)
        || source.match(/第\s*(\d{1,2})\s*季/);
      if (sourceMatch) return Number(sourceMatch[1]);
      return 0;
    },

    shouldGroupRenamePreviewBySeason() {
      // 预览统一使用季度折叠列表；单季/电影也走同一结构。
      return this.groupedRenamePreviewSeasons().length > 0;
    },

    groupedRenamePreviewSeasons() {
      // 优先使用服务端权威分组
      if (Array.isArray(this.renamePreview && this.renamePreview.groups) && this.renamePreview.groups.length) {
        const scopeAll = this.renamePreviewScope === 'all';
        return this.renamePreview.groups.map(group => {
          const items = (group.items || []).filter(item => (
            scopeAll
              ? item.skip_reason !== '目录暂不规划转存'
              : item.action === 'transfer'
          ));
          return {
            key: group.key || String(group.season || 'unknown'),
            season: group.season == null ? 0 : Number(group.season),
            label: group.label || (group.season ? `Season ${group.season}` : (this.newSubscription.media_type === 'movie' ? '电影' : '未识别季')),
            items,
            transferCount: Number(group.transfer_count || items.filter(item => item.action === 'transfer').length),
            skipCount: Number(group.skip_count || items.filter(item => item.action !== 'transfer').length)
          };
        }).filter(group => group.items.length > 0);
      }

      const groups = new Map();
      for (const item of this.visibleRenamePreviewItems()) {
        const season = this.renamePreviewItemSeason(item);
        const movie = this.newSubscription.media_type === 'movie';
        const key = movie ? 'movie' : (season > 0 ? String(season) : 'unknown');
        if (!groups.has(key)) {
          groups.set(key, {
            key,
            season: movie ? 0 : season,
            label: movie ? '电影' : (season > 0 ? `Season ${season}` : '未识别季'),
            items: [],
            transferCount: 0,
            skipCount: 0
          });
        }
        const group = groups.get(key);
        group.items.push(item);
        if (item.action === 'transfer') group.transferCount += 1;
        else group.skipCount += 1;
      }
      return Array.from(groups.values()).sort((left, right) => {
        const leftSeason = left.season > 0 ? left.season : 999;
        const rightSeason = right.season > 0 ? right.season : 999;
        return leftSeason - rightSeason;
      });
    },

    isRenamePreviewSeasonCollapsed(key) {
      const map = this.renamePreviewCollapsedSeasons || {};
      // 默认折叠；仅显式 false 时展开
      return map[key] !== false;
    },

    toggleRenamePreviewSeason(key) {
      const map = {...(this.renamePreviewCollapsedSeasons || {})};
      map[key] = !this.isRenamePreviewSeasonCollapsed(key);
      this.renamePreviewCollapsedSeasons = map;
    },

    collapseAllRenamePreviewSeasons() {
      const map = {};
      for (const group of this.groupedRenamePreviewSeasons()) {
        map[group.key] = true;
      }
      this.renamePreviewCollapsedSeasons = map;
    },

    expandAllRenamePreviewSeasons() {
      const map = {};
      for (const group of this.groupedRenamePreviewSeasons()) {
        map[group.key] = false;
      }
      this.renamePreviewCollapsedSeasons = map;
    },

    async previewSubscriptionRename(silent = false) {
      this.renamePreviewLoading = true;
      this.renamePreviewError = '';
      try {
        const response = await apiFetch('/api/subscriptions/rename-preview', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({
            subscription_id: this.subscriptionEditingId,
            title: this.newSubscription.title,
            url: this.newSubscription.url,
            password: this.newSubscription.password,
            media_type: this.newSubscription.media_type,
            ...this.seasonPayload(),
            start_episode_number: this.subscriptionStartEpisodePayload(),
            rules: this.buildSubscriptionRules(),
            sample_files: this.previewSampleFiles(),
            probe_source: !!this.newSubscription.preview_use_source_probe
          })
        });
        const result = await response.json().catch(() => ({}));
        if (response.ok && result.data) {
          this.renamePreview = result.data;
          this.renamePreviewCollapsedSeasons = {};
          if (this.shouldGroupRenamePreviewBySeason()) {
            this.collapseAllRenamePreviewSeasons();
          }
          const warning = String(result.data.probe_warning || '').trim();
          if (warning) {
            this.renamePreviewError = warning;
            if (!silent) this.showNotification('warning', warning);
          }
        } else {
          this.renamePreview = null;
          this.renamePreviewError = result.message || '预览失败';
          if (!silent) this.showNotification('error', this.renamePreviewError);
        }
      } catch (error) {
        this.renamePreview = null;
        this.renamePreviewError = this.apiErrorMessage(error, '预览失败');
        if (!silent) this.showNotification('error', this.renamePreviewError);
      } finally {
        this.renamePreviewLoading = false;
      }
    },

    // 为订阅选择快速目录
    // 浏览目标目录（复用转存目录浏览）
    async browseTargetDir() {
      this.transferTargetFid = this.newSubscription.target_fid || '0';
      this.transferTargetPath = this.newSubscription.target_path || '根目录';
      this.transferBrowseFidStack = [{fid: '0', name: '根目录'}];
      this.showTransferModal = true;
      this.transferingForSubscription = true;
      await this.loadTransferBrowse(this.transferTargetFid);
    },

    async openAria2DirBrowser() {
      const root = String(this.aria2DirForMediaType() || '').trim().replace(/\/+$/, '');
      if (!root) {
        this.showNotification('warning', '请先在系统设置中配置当前媒体类型的 Aria2 下载目录');
        return;
      }

      this.showAria2DirDialog = true;
      this.aria2DirError = '';
      const current = String(this.newSubscription.sync_download_dir || this.aria2DirForMediaType() || '').trim();
      const startPath = current === root || current.startsWith(`${root}/`) ? current : '';
      await this.loadAria2Dir(startPath);
    },

    async loadAria2Dir(path = '') {
      const requestId = ++this.aria2DirRequestId;
      this.aria2DirLoading = true;
      this.aria2DirError = '';
      try {
        const params = new URLSearchParams();
        params.set('media_type', this.newSubscription.media_type || 'series');
        if (path) params.set('path', path);
        const result = await apiData(`/api/drive/aria2/browse?${params.toString()}`);
        if (requestId !== this.aria2DirRequestId) return;
        if (result.success) {
          this.aria2DirItems = result.items || [];
          this.aria2DirRoot = result.root || '';
          this.aria2DirCurrent = result.current || '';
          this.aria2DirParent = result.parent || '';
        } else {
          this.aria2DirItems = [];
          this.aria2DirError = result.message || result.error || '读取 Aria2 下载目录失败';
        }
      } catch (error) {
        if (requestId !== this.aria2DirRequestId) return;
        console.error('读取 Aria2 下载目录失败:', error);
        this.aria2DirError = this.apiErrorMessage(error, '读取 Aria2 下载目录失败');
      } finally {
        if (requestId === this.aria2DirRequestId) {
          this.aria2DirLoading = false;
        }
      }
    },

    async aria2DirEnter(item) {
      if (!item || !item.path) return;
      await this.loadAria2Dir(item.path);
    },

    async aria2DirBack() {
      if (!this.aria2DirParent) return;
      await this.loadAria2Dir(this.aria2DirParent);
    },

    selectAria2Dir(path = this.aria2DirCurrent) {
      if (!path) return;
      this.newSubscription.sync_download_dir = path;
      this.showAria2DirDialog = false;
    },

    // 确认订阅
    async confirmSubscription() {
      if (this.subscriptionSaving) return;
      if (!this.newSubscription.title.trim()) {
        this.showNotification('error', '请输入订阅名称');
        return;
      }

      if (!this.newSubscription.url) {
        this.showNotification('error', '缺少分享链接');
        return;
      }

      this.subscriptionSaving = true;
      try {
        const form = this.newSubscription;
        if (!await this.validateSubscriptionResourceSelection()) return;
        if (this.newSubscription !== form) return;
        if (this.subscriptionEditingId) {
          await this.updateSubscription();
        } else if (this.newSubscription.media_type === 'movie' || this.subscriptionMode === 'once') {
          await this.doOneTimeTransfer();
        } else {
          await this.createContinuousSubscription();
        }
      } finally {
        this.subscriptionSaving = false;
      }
    },

    // 一次性转存
    async doOneTimeTransfer() {
      try {
        const form = this.newSubscription;
        const movie = this.newSubscription.media_type === 'movie';
        const selectedSave = movie || !!this.newSubscription.preferred_resolution;
        const saveOptions = selectedSave ? {
          title: this.newSubscription.title,
          media_type: this.newSubscription.media_type,
          preferred_resolution: this.newSubscription.preferred_resolution || '',
          file_ids: movie && this.selectedMovieResource ? [this.selectedMovieResource.file_key] : [],
          target_dir: movie ? this.resolveSubscriptionTargetDir() : '',
          sync_download_enabled: movie && !!this.newSubscription.sync_download_enabled,
          sync_download_dir: movie ? this.resolvedSubscriptionAria2Dir() : ''
        } : null;
        const data = await apiData('/api/transfer', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({
            url: this.newSubscription.url,
            passcode: this.newSubscription.password || '',
            target_fid: this.newSubscription.target_fid || '0',
            ...(saveOptions ? {save_options: saveOptions} : {})
          })
        });

        if (data.success) {
          this.showNotification('success', data.message || '转存任务已创建');
          if (this.newSubscription === form) this.showSubscriptionDialog = false;
          await this.loadJobs();
          await this.loadNotifications();
        } else {
          this.showNotification('error', data.message || '转存失败');
          await this.loadNotifications();
        }
      } catch (error) {
        console.error('转存失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '转存失败'));
      }
    },

    // 创建持续订阅
    async createContinuousSubscription() {
      try {
        const form = this.newSubscription;
        const wasOpen = this.showSubscriptionDialog;
        await this.applyMagicTitleMatch({silent: true});
        if (this.newSubscription !== form || (wasOpen && !this.showSubscriptionDialog)) return;
        // 元数据匹配也可能把媒体类型识别为电影，不能再进入追更分支。
        if (this.newSubscription.media_type === 'movie') {
          if (await this.validateSubscriptionResourceSelection()) await this.doOneTimeTransfer();
          return;
        }
        const rules = this.buildSubscriptionRules();

        const response = await apiFetch('/api/subscriptions', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({
            title: this.newSubscription.title,
            url: this.newSubscription.url,
            password: this.newSubscription.password,
            media_type: this.newSubscription.media_type,
            ...this.seasonPayload(),
            start_episode_number: this.subscriptionStartEpisodePayload(),
            target_dir: rules.target_dir,
            target_fid: this.newSubscription.target_fid || '0',
            rename_template: rules.rename_template,
            notify_only: this.newSubscription.notify_only,
            sync_download_enabled: !!this.newSubscription.sync_download_enabled,
            sync_download_dir: this.newSubscription.sync_download_dir,
            metadata: this.newSubscription.metadata,
            rule_preset_id: this.newSubscription.rule_preset_id || '',
            rules
          })
        });

        const result = await response.json();

        if (response.ok && result.data) {
          // 订阅创建成功后立即检查；是否转存由自动化设置决定。
          this.showNotification('success', '订阅创建成功，正在检查更新...');
          if (this.newSubscription === form) this.showSubscriptionDialog = false;

          const subId = result.data.id;
          // 立即触发检查
          await this.checkSubscription(subId, {forceTransfer: true});
          await this.loadSubscriptions();
        } else {
          this.showNotification('error', result.message || '创建订阅失败');
        }
      } catch (error) {
        console.error('创建订阅失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '创建订阅失败'));
      }
    },

    async updateSubscription() {
      try {
        const form = this.newSubscription;
        const editingId = this.subscriptionEditingId;
        const rules = this.buildSubscriptionRules();
        const payload = {
          title: this.newSubscription.title,
          url: this.newSubscription.url,
          password: this.newSubscription.password,
          media_type: this.newSubscription.media_type,
          ...this.seasonPayload(),
          start_episode_number: this.subscriptionStartEpisodePayload(),
          notify_only: this.newSubscription.notify_only,
          sync_download_enabled: !!this.newSubscription.sync_download_enabled,
          sync_download_dir: this.newSubscription.sync_download_dir,
          keep_progress_on_source_change: !!this.newSubscription.keep_progress_on_source_change,
          continue_from_current_episode: !!this.newSubscription.continue_from_current_episode,
          metadata: this.newSubscription.metadata,
          rule_preset_id: this.newSubscription.rule_preset_id || '',
          rules,
          target_dir: rules.target_dir,
          rename_template: rules.rename_template
        };
        const response = await apiFetch(`/api/subscriptions/${this.subscriptionEditingId}`, {
          method: 'PUT',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify(payload)
        });
        const result = await response.json().catch(() => ({}));
        if (response.ok && result.data) {
          this.showNotification('success', '订阅已保存');
          if (this.newSubscription === form && this.subscriptionEditingId === editingId) {
            this.showSubscriptionDialog = false;
            this.subscriptionEditingId = null;
          }
          await this.loadSubscriptions();
        } else {
          this.showNotification('error', result.message || '保存订阅失败');
        }
      } catch (error) {
        console.error('保存订阅失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '保存订阅失败'));
      }
    },

    async loadTransferBrowse(fid) {
      // 请求序号：快速连续进入两层目录时丢弃过期响应，避免列表与
      // transferTargetFid 指向不同目录，确认后转存到非预期位置。
      const requestId = ++this.transferBrowseRequestId;
      try {
        const data = await apiData(`/api/drive?fid=${fid}`);
        if (requestId !== this.transferBrowseRequestId) return;
        this.transferBrowseItems = data.list || [];
      } catch (error) {
        if (requestId !== this.transferBrowseRequestId) return;
        console.error('加载目录失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '加载目录失败'));
      }
    },

    async transferBrowseEnter(item) {
      if (item.file) return; // 只能进入文件夹
      this.transferBrowseFidStack.push({fid: item.fid, name: item.file_name});
      this.transferTargetFid = item.fid;
      this.transferTargetPath = this.transferBrowseFidStack.map(f => f.name).join(' / ');
      await this.loadTransferBrowse(item.fid);
    },

    async transferBrowseBack() {
      if (this.transferBrowseFidStack.length <= 1) return;
      this.transferBrowseFidStack.pop();
      const current = this.transferBrowseFidStack[this.transferBrowseFidStack.length - 1];
      this.transferTargetFid = current.fid;
      this.transferTargetPath = this.transferBrowseFidStack.map(f => f.name).join(' / ');
      await this.loadTransferBrowse(current.fid);
    },

    closeTransferModal() {
      this.showTransferModal = false;
      this.transferingForSubscription = false;
    },

    async confirmTransfer() {
      // 订阅向导里选目录：写回 target_fid/path，不发起转存
      if (this.transferingForSubscription) {
        this.newSubscription.target_fid = this.transferTargetFid || '0';
        this.newSubscription.target_path = this.transferTargetPath || '';
        if (this.transferTargetPath && this.transferTargetPath !== '根目录') {
          this.newSubscription.custom_dir = true;
          this.newSubscription.target_dir_name = this.transferTargetPath.startsWith('/')
            ? this.transferTargetPath
            : `/${this.transferTargetPath.split(' / ').filter(Boolean).join('/')}`;
        } else {
          this.newSubscription.custom_dir = false;
          this.newSubscription.target_dir_name = '';
        }
        this.closeTransferModal();
        this.transferTargetResult = null;
        this.showNotification('success', '已选择目标目录');
        return;
      }

      // transferTargetResult 从未被赋值：转存弹窗只承担「订阅目标目录
      // 选择器」职责，手动转存走搜索页的独立流程。此处保留空值守卫，
      // 不实现不可达的手动转存分支，避免误导后续维护。
      if (!this.transferTargetResult) return;

      this.closeTransferModal();
    },

    async selectQuickDir(dirType) {
      const selected = this.configuredDirectoryByType(dirType, true);
      if (!selected) return;

      // 如果是根目录，直接设置
      if (dirType === 'root') {
        this.transferTargetFid = '0';
        this.transferTargetPath = '根目录';
        this.transferBrowseFidStack = [{fid: '0', name: '根目录'}];
        await this.loadTransferBrowse('0');
        return;
      }

      try {
        // 调用 API 查找路径对应的 fid
        const data = await apiData(`/api/drive/find-path?path=${encodeURIComponent(selected.path)}`);

        if (data.found && data.fid) {
          this.transferTargetFid = data.fid;
          this.transferTargetPath = selected.path;
          this.transferBrowseFidStack = [{fid: '0', name: '根目录'}, {fid: data.fid, name: selected.name}];
          await this.loadTransferBrowse(data.fid);
          this.showNotification('success', `已切换到 ${selected.name}`);
        } else {
          this.showNotification('warning', `目录 ${selected.path} 不存在，请先在网盘中创建或手动浏览选择`);
        }
      } catch (error) {
        console.error('查找目录失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '查找目录失败'));
      }
    },

    // ===== 订阅 =====
    async openSubscriptionDetail(subscriptionOrId, pushHistory = true) {
      const id = typeof subscriptionOrId === 'string' ? subscriptionOrId : (subscriptionOrId && subscriptionOrId.id);
      if (!id) return;
      const changed = this.selectedSubscriptionId !== id || this.currentTab !== 'subscriptions';
      this.currentTab = 'subscriptions';
      this.selectedSubscriptionId = id;
      this.subscriptionDetailError = '';
      this.subscriptionEpisodeFilter = 'all';
      this.subscriptionActivityLimit = 20;
      if (changed) this.subscriptionDetail = null;
      if (pushHistory && changed) this.pushRouteState();
      await this.loadSubscriptionDetail(id);
    },

    closeSubscriptionDetail(pushHistory = true) {
      if (!this.selectedSubscriptionId) return;
      this.selectedSubscriptionId = '';
      this.subscriptionDetailRequestId += 1;
      this.subscriptionDetailLoading = false;
      this.subscriptionDetail = null;
      this.subscriptionDetailError = '';
      this.subscriptionAutomationPipeline = null;
      this.subscriptionAutomationError = '';
      this.subscriptionEpisodeFilter = 'all';
      if (pushHistory) this.pushRouteState();
    },

    async loadSubscriptionDetail(id = this.selectedSubscriptionId) {
      if (!id) return;
      const requestId = ++this.subscriptionDetailRequestId;
      this.subscriptionDetailLoading = true;
      this.subscriptionDetailError = '';
      try {
        const response = await apiFetch(`/api/subscriptions/${encodeURIComponent(id)}/status`, {cache: 'no-store'});
        const result = await response.json();
        if (requestId !== this.subscriptionDetailRequestId || this.selectedSubscriptionId !== id) return;
        this.subscriptionDetail = result.data || null;
        await this.loadSubscriptionAutomation(id, requestId);
        const updated = this.subscriptionDetail && this.subscriptionDetail.subscription;
        if (updated) {
          const index = this.subscriptions.findIndex(sub => sub.id === updated.id);
          if (index >= 0) this.subscriptions.splice(index, 1, updated);
        }
      } catch (error) {
        console.error('加载订阅详情失败:', error);
        if (requestId === this.subscriptionDetailRequestId && this.selectedSubscriptionId === id) {
          this.subscriptionDetailError = this.apiErrorMessage(error, '加载订阅详情失败');
        }
      } finally {
        if (requestId === this.subscriptionDetailRequestId) this.subscriptionDetailLoading = false;
      }
    },

    setSubscriptionEpisodeFilter(filter) {
      if (['all', 'missing', 'pending', 'ready', 'recent'].includes(filter)) {
        this.subscriptionEpisodeFilter = filter;
      }
    },

    async loadSubscriptionAutomation(id = this.selectedSubscriptionId, requestId = this.subscriptionDetailRequestId) {
      if (!id) return;
      this.subscriptionAutomationLoading = true;
      this.subscriptionAutomationError = '';
      try {
        const data = await apiData(`/api/subscriptions/${encodeURIComponent(id)}/pipeline`, {cache: 'no-store'});
        if (requestId === this.subscriptionDetailRequestId && this.selectedSubscriptionId === id) {
          this.subscriptionAutomationPipeline = data;
        }
      } catch (error) {
        if (requestId === this.subscriptionDetailRequestId) this.subscriptionAutomationError = this.apiErrorMessage(error, '加载结构化流水线失败');
      } finally {
        if (requestId === this.subscriptionDetailRequestId) this.subscriptionAutomationLoading = false;
      }
    },

    automationStageLabel(stage) { return automationEventTools.stageLabel(stage); },
    automationStatusLabel(status) { return automationEventTools.statusLabel(status); },
    automationStatusTone(status) { return automationEventTools.statusTone(status); },
    automationEventDuration(event) { return automationEventTools.duration(event); },
    automationCanRetry(event) { return automationEventTools.canRetry(event); },
    get subscriptionAutomationTimeline() { return automationEventTools.timeline ? automationEventTools.timeline((this.subscriptionAutomationPipeline && this.subscriptionAutomationPipeline.events) || [], 100) : []; },
    async copySubscriptionAutomationTimeline() {
      const value = ux.safeJson ? ux.safeJson(this.subscriptionAutomationTimeline) : JSON.stringify(this.subscriptionAutomationTimeline, null, 2);
      await this.copyText(value);
    },

    async retryAutomationEvent(event) {
      if (!event || !event.id || !this.automationCanRetry(event)) return;
      this.automationRetryingId = event.id;
      try {
        const result = await apiData(`/api/automation/events/${encodeURIComponent(event.id)}/retry`, {method: 'POST'});
        this.showNotification('success', result.message || '已创建重试');
        await Promise.all([this.loadSubscriptionAutomation(), this.loadJobs()]);
      } catch (error) {
        this.showNotification('error', this.apiErrorMessage(error, '阶段重试失败'));
      } finally {
        this.automationRetryingId = '';
      }
    },

    subscriptionEpisodeFilterCount(filter) {
      return subscriptionDetailTools.episodeFilterCount(
        (this.subscriptionDetail && this.subscriptionDetail.episodes) || [],
        filter
      );
    },

    subscriptionEpisodeClass(episode) {
      return `subscription-episode-cell is-${subscriptionDetailTools.episodeStage(episode)}`;
    },

    subscriptionEpisodeLabel(episode) {
      return subscriptionDetailTools.episodeStageLabel(episode);
    },

    subscriptionEpisodeTitle(episode) {
      const files = (episode && episode.files) || [];
      const parts = [`第 ${episode.season || 1} 季 · 第 ${episode.episode} 集`, this.subscriptionEpisodeLabel(episode)];
      if (episode.download_status && episode.download_status !== 'disabled') parts.push(`下载: ${episode.download_status}`);
      if (files.length) parts.push(files.slice(0, 3).join(' / '));
      return parts.join(' · ');
    },

    subscriptionPipelineClass(step) {
      return `subscription-pipeline-step is-${(step && step.status) || 'idle'}`;
    },

    subscriptionPipelineStatusLabel(step) {
      return subscriptionDetailTools.pipelineStatusLabel(step && step.status);
    },

    subscriptionActivityTone(item) {
      return subscriptionDetailTools.activityTone(item);
    },

    subscriptionActivityKindLabel(item) {
      return {job: '任务', notification: '通知', check: '检查'}[(item && item.kind) || ''] || '记录';
    },

    subscriptionDetailProgressStyle() {
      const value = Math.max(0, Math.min(100, Number(this.subscriptionDetailSummary.completion_percent || 0)));
      return `width: ${value.toFixed(1)}%`;
    },

    async repairSubscriptionMissingEpisodes() {
      if (!this.selectedSubscriptionId) return;
      await this.checkSubscription(this.selectedSubscriptionId, {forceTransfer: true});
      await this.loadSubscriptionDetail(this.selectedSubscriptionId);
    },

    async loadSubscriptions() {
      // 请求序号：SSE 联动、手动检查、顶栏刷新并发触发时丢弃过期响应，
      // 避免先发出的请求后返回把订阅列表回退到旧进度。
      const requestId = ++this.subscriptionsRequestId;
      try {
        const response = await apiFetch('/api/subscriptions');
        if (requestId !== this.subscriptionsRequestId) return;
        if (!response.ok) {
          const result = await response.json().catch(() => ({}));
          throw new Error(result.message || result.error || `加载订阅失败 (${response.status})`);
        }
        const data = await response.json();
        if (requestId !== this.subscriptionsRequestId) return;
        this.subscriptions = data.data || [];
        this.subscriptionsLastLoadedAt = Date.now();
        if (typeof this.recoverRemoteImagesAfterDataRefresh === 'function') {
          this.recoverRemoteImagesAfterDataRefresh();
        }
        const currentIds = new Set(this.subscriptions.map(sub => sub.id));
        this.selectedSubscriptionIds = this.selectedSubscriptionIds.filter(id => currentIds.has(id));
        if (this.selectedSubscriptionId && !this.subscriptions.some(sub => sub.id === this.selectedSubscriptionId)) {
          this.closeSubscriptionDetail(false);
          this.replaceRouteState();
        }
      } catch (error) {
        if (requestId !== this.subscriptionsRequestId) return;
        console.error('加载订阅失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '加载订阅失败'));
      }
    },

    async checkSubscription(id, options = {}) {
      try {
        if (!options.silent) this.showNotification('info', '正在检查订阅...');
        // 手动检查默认允许转存；仅当调用方显式传入 forceTransfer:false 时关闭。
        const forceTransfer = options.forceTransfer !== false;
        const response = await apiFetch(`/api/subscriptions/${id}/check`, {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({force_transfer: forceTransfer})
        });
        const data = await response.json();

        if (response.ok && data.data) {
          const result = data.data;
          this.lastCheckResult = result;
          if (result.new_files.length > 0) {
            if (!options.silent) this.showNotification('success', `发现 ${result.new_files.length} 个新文件`);
          } else {
            if (!options.silent) this.showNotification('info', '无更新');
          }
          if (options.deferReload) return true;
          await this.loadSubscriptions();
          await this.loadJobs();
          await this.loadNotifications();
          if (this.selectedSubscriptionId === id) await this.loadSubscriptionDetail(id);
          return true;
        }
        if (!options.silent) this.showNotification('error', data.message || '检查失败');
        return false;
      } catch (error) {
        console.error('检查订阅失败:', error);
        if (!options.silent) this.showNotification('error', this.apiErrorMessage(error, '检查订阅失败'));
        return false;
      }
    },

    async checkAllSubscriptions() {
      this.checkingAllSubscriptions = true;
      try {
        this.showNotification('info', '正在批量检查订阅...');
        const response = await apiFetch('/api/subscriptions/check', {method: 'POST'});
        const result = await response.json().catch(() => ({}));

        if (response.ok && result.data) {
          const results = result.data || [];
          const newFileCount = results.reduce((sum, item) => sum + ((item.new_files || []).length), 0);
          const invalidCount = results.filter(item => item.became_invalid).length;
          const completedCount = results.filter(item => item.became_completed).length;
          if (newFileCount > 0) {
            this.showNotification('success', `批量检查完成，发现 ${newFileCount} 个新文件`);
          } else {
            this.showNotification('info', '批量检查完成，暂无更新');
          }
          if (invalidCount > 0 || completedCount > 0) {
            this.showNotification('info', `状态变化：${invalidCount} 个失效，${completedCount} 个完结`);
          }
          await this.loadSubscriptions();
          await this.loadJobs();
          await this.loadNotifications();
        } else {
          this.showNotification('error', result.message || result.error || '批量检查失败');
        }
      } catch (error) {
        console.error('批量检查订阅失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '批量检查失败'));
      } finally {
        this.checkingAllSubscriptions = false;
      }
    },

    async renameExistingFiles(id) {
      try {
        this.showNotification('info', '正在按订阅模板修复命名...');
        const response = await apiFetch(`/api/subscriptions/${id}/rename-existing`, {
          method: 'POST'
        });
        const result = await response.json();

        if (response.ok && result.data) {
          const count = result.data.renamed_count || 0;
          this.showNotification('success', `已重命名 ${count} 个文件`);
        } else {
          this.showNotification('error', result.message || '修复命名失败');
        }
      } catch (error) {
        console.error('修复命名失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '修复命名失败'));
      }
    },

    async scrapeSubscriptionMetadata(id) {
      try {
        this.showNotification('info', '已提交元数据刮削任务');
        const response = await apiFetch(`/api/subscriptions/${id}/metadata/scrape`, {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({overwrite: true})
        });
        const result = await response.json();

        if (response.ok && result.data) {
          this.upsertJob(result.data);
          await this.loadJobs();
        } else {
          this.showNotification('error', result.message || '提交刮削任务失败');
        }
      } catch (error) {
        console.error('提交刮削任务失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '提交刮削任务失败'));
      }
    },

    openManualMetadataScrape(sub) {
      if (!this.metadataSearchAvailable()) {
        this.showNotification('error', '请先在系统设置中配置 TMDB');
        return;
      }
      this.manualMetadataSubscriptionId = sub.id;
      this.manualMetadataSubscriptionTitle = this.subscriptionDisplayTitle(sub);
      this.manualMetadataQuery = (sub.metadata && sub.metadata.title) || sub.title || '';
      this.manualMetadataMediaType = sub.media_type || 'series';
      this.manualMetadataResults = [];
      this.showManualMetadataDialog = true;
      this.searchManualMetadata();
    },

    closeManualMetadataDialog() {
      this.showManualMetadataDialog = false;
      this.manualMetadataSubscriptionId = '';
      this.manualMetadataSubscriptionTitle = '';
      this.manualMetadataQuery = '';
      this.manualMetadataResults = [];
    },

    async searchManualMetadata() {
      const query = this.manualMetadataQuery.trim();
      if (!query) {
        this.showNotification('warning', '请输入元数据搜索关键词');
        return;
      }
      this.manualMetadataSearching = true;
      try {
        const params = new URLSearchParams({
          query,
          media_type: this.manualMetadataMediaType || 'series'
        });
        const response = await apiFetch(`/api/metadata/search?${params.toString()}`);
        const data = await response.json();
        if (response.ok) {
          this.manualMetadataResults = data.data || [];
          if (this.manualMetadataResults.length === 0) {
            this.showNotification('warning', '未匹配到媒体元数据');
          }
        } else {
          this.showNotification('error', data.message || '元数据搜索失败');
        }
      } catch (error) {
        console.error('元数据搜索失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '元数据搜索失败'));
      } finally {
        this.manualMetadataSearching = false;
      }
    },

    async applyManualMetadata(item) {
      if (!this.manualMetadataSubscriptionId || !item) return;
      this.manualMetadataApplying = true;
      try {
        const response = await apiFetch(`/api/subscriptions/${this.manualMetadataSubscriptionId}`, {
          method: 'PUT',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({metadata: item})
        });
        const result = await response.json().catch(() => ({}));
        if (response.ok && result.data) {
          this.showNotification('success', '已应用媒体元数据');
          this.closeManualMetadataDialog();
          await this.loadSubscriptions();
        } else {
          this.showNotification('error', result.message || '应用元数据失败');
        }
      } catch (error) {
        console.error('应用元数据失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '应用元数据失败'));
      } finally {
        this.manualMetadataApplying = false;
      }
    },

    async scrapeAllSubscriptionMetadata(options = {}) {
      this.scrapingAllMetadata = true;
      try {
        const overwrite = options.overwrite !== false;
        this.showNotification('info', overwrite ? '已提交批量元数据刷新任务' : '已提交批量元数据补全任务');
        const response = await apiFetch('/api/subscriptions/metadata/scrape', {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({overwrite})
        });
        const result = await response.json();

        if (response.ok && result.data) {
          this.upsertJob(result.data);
          await this.loadJobs();
        } else {
          this.showNotification('error', result.message || '提交批量刮削任务失败');
        }
      } catch (error) {
        console.error('提交批量刮削任务失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '提交批量刮削任务失败'));
      } finally {
        this.scrapingAllMetadata = false;
      }
    },

    async openSourceSwitchDialog(sub) {
      this.sourceSwitchSubscriptionId = sub.id;
      this.sourceSwitchSubscriptionTitle = this.subscriptionDisplayTitle(sub);
      this.sourceSwitchCandidates = Array.isArray(sub.source_candidates) ? [...sub.source_candidates] : [];
      this.sourceSwitchError = '';
      this.sourceSwitchApplyingId = '';
      this.sourceSwitchPreviewingId = '';
      this.sourceSwitchPreview = null;
      this.sourceSwitchHistory = [];
      this.showSourceSwitchDialog = true;
      await Promise.all([this.loadSourceCandidates(), this.loadSourceSwitchHistory()]);
    },

    closeSourceSwitchDialog() {
      this.showSourceSwitchDialog = false;
      this.sourceSwitchSubscriptionId = '';
      this.sourceSwitchSubscriptionTitle = '';
      this.sourceSwitchCandidates = [];
      this.sourceSwitchPreview = null;
      this.sourceSwitchHistory = [];
      this.sourceSwitchError = '';
      this.sourceSwitchApplyingId = '';
      this.sourceSwitchPreviewingId = '';
    },

    normalizeSourceCandidatesPayload(payload) {
      const candidates = Array.isArray(payload) ? payload : (payload && Array.isArray(payload.data) ? payload.data : []);
      return sourceSwitchTools.sortCandidates(candidates);
    },

    async loadSourceCandidates() {
      if (!this.sourceSwitchSubscriptionId) return;
      this.sourceSwitchLoading = true;
      this.sourceSwitchError = '';
      try {
        const result = await apiData(`/api/subscriptions/${this.sourceSwitchSubscriptionId}/source-candidates`, {cache: 'no-store'});
        this.sourceSwitchCandidates = this.normalizeSourceCandidatesPayload(result);
      } catch (error) {
        this.sourceSwitchError = this.apiErrorMessage(error, '读取换源候选失败');
      } finally {
        this.sourceSwitchLoading = false;
      }
    },

    async searchSourceCandidates() {
      if (!this.sourceSwitchSubscriptionId) return;
      this.sourceSwitchSearching = true;
      this.sourceSwitchError = '';
      try {
        const result = await apiData(`/api/subscriptions/${this.sourceSwitchSubscriptionId}/source-candidates/search`, {
          method: 'POST'
        });
        this.sourceSwitchCandidates = this.normalizeSourceCandidatesPayload(result);
        if (this.sourceSwitchCandidates.length > 0) {
          this.showNotification('success', `找到 ${this.sourceSwitchCandidates.length} 个换源候选`);
        } else {
          this.showNotification('warning', '未找到换源候选');
        }
        await this.loadSubscriptions();
      } catch (error) {
        this.sourceSwitchError = this.apiErrorMessage(error, '搜索换源候选失败');
        this.showNotification('error', this.sourceSwitchError);
      } finally {
        this.sourceSwitchSearching = false;
      }
    },

    async loadSourceSwitchHistory() {
      if (!this.sourceSwitchSubscriptionId) return;
      this.sourceSwitchHistoryLoading = true;
      try {
        const result = await apiData(`/api/subscriptions/${this.sourceSwitchSubscriptionId}/source-history`, {cache: 'no-store'});
        this.sourceSwitchHistory = Array.isArray(result) ? result : [];
      } catch (error) {
        this.sourceSwitchError = this.apiErrorMessage(error, '读取换源历史失败');
      } finally {
        this.sourceSwitchHistoryLoading = false;
      }
    },

    async previewSourceCandidate(candidate) {
      if (!this.sourceSwitchSubscriptionId || !candidate || !candidate.id) return null;
      this.sourceSwitchPreviewingId = candidate.id;
      this.sourceSwitchError = '';
      try {
        const preview = await apiData(`/api/subscriptions/${this.sourceSwitchSubscriptionId}/source-candidates/preview`, {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({candidate_id: candidate.id})
        });
        this.sourceSwitchPreview = preview;
        const index = this.sourceSwitchCandidates.findIndex(item => item.id === candidate.id);
        if (index >= 0 && preview.candidate) this.sourceSwitchCandidates.splice(index, 1, preview.candidate);
        return preview;
      } catch (error) {
        this.sourceSwitchError = this.apiErrorMessage(error, '候选预览失败');
        this.showNotification('error', this.sourceSwitchError);
        return null;
      } finally {
        this.sourceSwitchPreviewingId = '';
      }
    },

    async rollbackSourceSwitch() {
      if (!this.sourceSwitchSubscriptionId || this.sourceSwitchRollbackLoading) return;
      if (!await this.requestDangerConfirmation({title:'回滚订阅来源', message:'回滚会保留当前追更和转存记录，并立即检查旧来源。'})) return;
      this.sourceSwitchRollbackLoading = true;
      this.sourceSwitchError = '';
      try {
        const result = await apiData(`/api/subscriptions/${this.sourceSwitchSubscriptionId}/source-history/rollback`, {method: 'POST'});
        this.showNotification('success', result.message || '来源已回滚');
        await Promise.all([this.loadSubscriptions(), this.loadSourceCandidates(), this.loadSourceSwitchHistory()]);
      } catch (error) {
        this.sourceSwitchError = this.apiErrorMessage(error, '来源回滚失败');
        this.showNotification('error', this.sourceSwitchError);
      } finally {
        this.sourceSwitchRollbackLoading = false;
      }
    },

    async applySourceCandidate(candidate) {
      if (!this.sourceSwitchSubscriptionId || !candidate || !candidate.id) return;
      // 只复用探测成功的预览：探测失败可能只是上游瞬时抖动，重新探测比让按钮一直点不动更合理。
      const cached = sourceSwitchTools.previewMatches(this.sourceSwitchPreview, candidate.id) && this.sourceSwitchPreview.probe_ok
        ? this.sourceSwitchPreview
        : null;
      const preview = cached || await this.previewSourceCandidate(candidate);
      if (!preview || !preview.probe_ok) {
        this.sourceSwitchError = preview && preview.warnings && preview.warnings.length
          ? `候选探测失败：${preview.warnings.join('；')}`
          : '候选分享无法访问，请稍后重试或换一个候选';
        this.showNotification('error', this.sourceSwitchError);
        return;
      }
      if (preview.quality_matches === false) {
        this.sourceSwitchError = '候选不含订阅所选画质，禁止换源（含强制）';
        this.showNotification('error', this.sourceSwitchError);
        return;
      }
      if (preview.season_matches === false) {
        this.sourceSwitchError = '候选季度与订阅不匹配，禁止换源（含强制）';
        this.showNotification('error', this.sourceSwitchError);
        return;
      }
      const force = !preview.can_apply;
      if (force) {
        const warnings = (preview.warnings || []).join('；') || '未通过全部安全检查';
        const ok = this.requestDangerConfirmation
          ? await this.requestDangerConfirmation({
            title: '强制换源',
            message: `该候选存在风险：${warnings}\n\n注意：强制仅可越过进度/分数/冷却，不可越过季度及所选画质匹配。仍要切换吗？`,
            phrase: 'FORCE'
          })
          : window.confirm(`该候选存在风险：${warnings}。仍要切换吗？`);
        if (!ok) return;
      }
      this.sourceSwitchApplyingId = candidate.id;
      this.sourceSwitchError = '';
      try {
        const result = await apiData(`/api/subscriptions/${this.sourceSwitchSubscriptionId}/source-candidates/apply`, {
          method: 'POST',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({candidate_id: candidate.id, force})
        });
        if (result.success === false) {
          this.sourceSwitchError = result.message || result.error || '应用换源失败';
          this.showNotification('error', this.sourceSwitchError);
          return;
        }
        this.showNotification('success', result.message || '换源成功');
        if (result.check_summary) {
          this.showNotification('info', result.check_summary);
        }
        if (result.check_error) {
          this.showNotification('warning', result.check_error);
        }
        this.closeSourceSwitchDialog();
        this.subscriptionActionMenuId = '';
        await this.loadSubscriptions();
        await this.loadNotifications();
      } catch (error) {
        this.sourceSwitchError = this.apiErrorMessage(error, '应用换源失败');
        this.showNotification('error', this.sourceSwitchError);
      } finally {
        this.sourceSwitchApplyingId = '';
      }
    },

    sourceCandidateQuality(candidate) {
      return sourceSwitchTools.quality(candidate);
    },

    sourceCandidateEpisodeRange(candidate) {
      return sourceSwitchTools.episodeRange(candidate);
    },

    sourceCandidateApplyState(candidate) {
      return sourceSwitchTools.applyButtonState(
        this.sourceSwitchPreview,
        candidate && candidate.id,
        this.sourceSwitchApplyingId,
        this.sourceSwitchPreviewingId
      );
    },

    sourceSwitchHistoryLabel(item) {
      return sourceSwitchTools.historyLabel(item);
    },

    sourceCandidateHost(candidate) {
      try {
        return new URL(candidate.url).host;
      } catch (_) {
        return candidate && candidate.url ? candidate.url : '-';
      }
    },

    sourceCandidateNote(candidate) {
      const note = (candidate && candidate.note || '').trim();
      return note || this.sourceCandidateHost(candidate);
    },

    sourceCandidateMeta(candidate) {
      const source = (candidate && candidate.source) || '未知来源';
      const time = candidate && candidate.discovered_at ? this.formatTime(candidate.discovered_at) : '-';
      return `${source} · ${time}`;
    },

    toggleSubscriptionActionMenu(id) {
      this.subscriptionActionMenuId = this.subscriptionActionMenuId === id ? '' : id;
    },

    // 行内副标题：来源标签，退回目标目录
    subscriptionSubtitle(sub) {
      return this.subscriptionSourceLabel(sub) || (sub && sub.rules && sub.rules.target_dir) || '-';
    },

    // 表格与海报视图共用的"更多"菜单（label 用于表格，short 用于海报卡片）
    subscriptionMenuActions(sub) {
      const completed = this.subscriptionStatusKey(sub) === 'completed';
      const movie = sub && sub.media_type === 'movie';
      return [
        {id: 'edit', label: '编辑订阅', short: '编辑'},
        {id: 'rename', label: '修复命名', short: '修复'},
        {id: 'scrape', label: '自动刮削', short: '刮削'},
        {id: 'manual-scrape', label: '手动刮削', short: '手动'},
        {id: 'source-switch', label: '换源', short: '换源'},
        completed
          ? {id: 'reopen', label: movie ? '恢复待保存' : '重新追更', short: movie ? '待保存' : '追更'}
          : {id: 'complete', label: movie ? '标记已保存' : '标记完结', short: movie ? '已保存' : '完结'},
        {id: 'delete', label: '删除', short: '删除', danger: true}
      ];
    },

    runSubscriptionMenuAction(actionId, sub) {
      this.subscriptionActionMenuId = '';
      if (!sub) return;
      if (actionId === 'edit') this.openEditSubscriptionDialog(sub);
      else if (actionId === 'rename') this.renameExistingFiles(sub.id);
      else if (actionId === 'scrape') this.scrapeSubscriptionMetadata(sub.id);
      else if (actionId === 'manual-scrape') this.openManualMetadataScrape(sub);
      else if (actionId === 'source-switch') this.openSourceSwitchDialog(sub);
      else if (actionId === 'complete') this.setSubscriptionCompleted(sub, true);
      else if (actionId === 'reopen') this.setSubscriptionCompleted(sub, false);
      else if (actionId === 'delete') this.deleteSubscription(sub.id);
    },

    /// 手动纠正完结状态：自动判定依赖总集数和文件名解析，两者都可能缺失。
    async setSubscriptionCompleted(sub, completed) {
      if (!sub || !sub.id) return;
      try {
        await apiData(`/api/subscriptions/${sub.id}`, {
          method: 'PUT',
          headers: {'Content-Type': 'application/json'},
          body: JSON.stringify({completed})
        });
        this.showNotification('success', sub.media_type === 'movie' ? (completed ? '已标记为保存完成' : '已恢复待保存状态，电影不会定时追更') : (completed ? '已标记为完结' : '已恢复追更'));
        await this.loadSubscriptions();
        if (this.selectedSubscriptionId === sub.id) await this.loadSubscriptionDetail(sub.id);
      } catch (error) {
        this.showNotification('error', this.apiErrorMessage(error, completed ? '标记完结失败' : '恢复追更失败'));
      }
    },

    async deleteSubscription(id) {
      if (this.requestDangerConfirmation && !await this.requestDangerConfirmation({title:'删除订阅', message:'订阅配置将被永久删除，媒体文件不会删除。', phrase:'DELETE'})) return;
      try {
        const response = await apiFetch(`/api/subscriptions/${id}?confirm=${encodeURIComponent(id)}`, {method: 'DELETE'});
        if (response.ok) {
          this.showNotification('success', '已删除');
          if (this.selectedSubscriptionId === id) this.closeSubscriptionDetail();
          await this.loadSubscriptions();
        }
      } catch (error) {
        console.error('删除失败:', error);
        this.showNotification('error', this.apiErrorMessage(error, '删除订阅失败'));
      }
    },

    // ===== 通知 =====
    get filteredSubscriptions() {
      return this.subscriptions.filter(sub => this.subscriptionStatusKey(sub) === this.subscriptionStatusTab);
    },

    get visibleFilteredSubscriptions() {
      return ux.visibleWindow ? ux.visibleWindow(this.filteredSubscriptions, this.subscriptionVisibleLimit, 1000) : this.filteredSubscriptions.slice(0, this.subscriptionVisibleLimit);
    },

    get hasMoreSubscriptions() { return this.visibleFilteredSubscriptions.length < this.filteredSubscriptions.length; },
    get allVisibleSubscriptionsSelected() {
      return this.visibleFilteredSubscriptions.length > 0 && this.visibleFilteredSubscriptions.every(sub => this.selectedSubscriptionIds.includes(sub.id));
    },

    setSubscriptionStatusTab(value) {
      if (!['active','invalid','completed'].includes(value)) return;
      this.subscriptionStatusTab = value; this.subscriptionVisibleLimit = 100;
      if (ux.writePreference) ux.writePreference('subscriptions.status', value);
    },
    setSubscriptionViewMode(value) {
      if (!['table','poster'].includes(value)) return;
      this.subscriptionViewMode = value;
      if (ux.writePreference) ux.writePreference('subscriptions.view', value);
    },
    loadSubscriptionPreferences() {
      if (!ux.readPreference) return;
      this.subscriptionStatusTab = ux.readPreference('subscriptions.status', 'active', ['active','invalid','completed']);
      this.subscriptionViewMode = ux.readPreference('subscriptions.view', 'poster', ['table','poster']);
    },
    toggleSubscriptionSelection(id) {
      this.selectedSubscriptionIds = this.selectedSubscriptionIds.includes(id) ? this.selectedSubscriptionIds.filter(value => value !== id) : [...this.selectedSubscriptionIds, id];
    },
    toggleAllVisibleSubscriptions() {
      const visible = this.visibleFilteredSubscriptions.map(sub => sub.id);
      this.selectedSubscriptionIds = this.allVisibleSubscriptionsSelected ? this.selectedSubscriptionIds.filter(id => !visible.includes(id)) : [...new Set([...this.selectedSubscriptionIds, ...visible])];
    },
    async batchCheckSelectedSubscriptions() {
      const ids = [...this.selectedSubscriptionIds]; if (!ids.length || this.subscriptionBatchLoading) return;
      this.subscriptionBatchLoading = true;
      try {
        const run = id => this.checkSubscription(id, {silent:true, deferReload:true});
        const results = await (ux.runPool ? ux.runPool(ids, 3, run) : Promise.all(ids.map(run)));
        await Promise.all([this.loadSubscriptions(), this.loadJobs(), this.loadNotifications()]);
        // 失败计数：全失败时报错而不是固定报成功，让用户知道要重试。
        const failedCount = results.filter(ok => ok === false).length;
        if (failedCount === ids.length) {
          this.showNotification('error', `批量检查失败：${failedCount} 个订阅全部失败，请稍后重试`);
        } else if (failedCount > 0) {
          this.showNotification('warning', `已检查 ${ids.length - failedCount} 个订阅，${failedCount} 个失败`);
        } else {
          this.showNotification('success', `已检查 ${ids.length} 个订阅`);
        }
      } finally { this.subscriptionBatchLoading = false; }
    },
    async batchDeleteSelectedSubscriptions() {
      const ids = [...this.selectedSubscriptionIds]; if (!ids.length || this.subscriptionBatchLoading) return;
      const approved = await this.requestDangerConfirmation({title:'批量删除订阅', message:`将永久删除 ${ids.length} 个订阅。`, phrase:'DELETE'});
      if (!approved) return;
      this.subscriptionBatchLoading = true;
      try {
        const remove = id => apiFetch(`/api/subscriptions/${encodeURIComponent(id)}?confirm=${encodeURIComponent(id)}`, {method:'DELETE'});
        await (ux.runPool ? ux.runPool(ids, 3, remove) : Promise.all(ids.map(remove)));
        this.selectedSubscriptionIds = []; await this.loadSubscriptions(); this.showNotification('success', `已删除 ${ids.length} 个订阅`);
      } catch (error) { this.showNotification('error', this.apiErrorMessage(error, '批量删除失败')); }
      finally { this.subscriptionBatchLoading = false; }
    },

    get selectedSubscription() {
      return (this.subscriptionDetail && this.subscriptionDetail.subscription)
        || this.subscriptions.find(sub => sub.id === this.selectedSubscriptionId)
        || null;
    },

    get subscriptionDetailSummary() {
      return (this.subscriptionDetail && this.subscriptionDetail.summary) || {
        expected_count: 0, discovered_count: 0, transferred_count: 0, downloaded_count: 0,
        missing_count: 0, pending_transfer_count: 0, pending_download_count: 0,
        completion_percent: 0, target_episode: null, data_inferred: false, grid_truncated: false
      };
    },

    get visibleSubscriptionEpisodes() {
      return subscriptionDetailTools.filterEpisodes(
        (this.subscriptionDetail && this.subscriptionDetail.episodes) || [],
        this.subscriptionEpisodeFilter
      );
    },

    get visibleSubscriptionEpisodeGroups() {
      const groups = new Map();
      for (const episode of this.visibleSubscriptionEpisodes) {
        const season = Number(episode.season || 1);
        if (!groups.has(season)) groups.set(season, {season, episodes: []});
        groups.get(season).episodes.push(episode);
      }
      return [...groups.values()].sort((left, right) => left.season - right.season);
    },

    get subscriptionMissingEpisodeLabels() {
      return ((this.subscriptionDetail && this.subscriptionDetail.episodes) || [])
        .filter(item => item.missing).slice(0, 8)
        .map(item => `S${item.season || 1}E${item.episode}`).join(' · ');
    },

    get subscriptionDetailActivity() {
      return subscriptionDetailTools.buildSubscriptionActivity(this.subscriptionDetail)
        .slice(0, this.subscriptionActivityLimit);
    },

    };
  }

  return {createStore};
});

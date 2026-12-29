// ==UserScript==
// @name         舟粥电台 · 抖音弹幕中继（适配器 A）
// @namespace    https://127.0.0.1/baishou
// @version      0.1.0
// @description  读取自己直播间页面的弹幕（昵称/粉丝团灯牌/内容），POST 到本机舟粥电台服务。只读，不碰 Cookie。
// @match        https://live.douyin.com/*
// @grant        GM_xmlhttpRequest
// @connect      127.0.0.1
// @run-at       document-idle
// ==/UserScript==

// 舟粥电台 · 适配器 A：油猴脚本
// 对应：FR-03 · ADR-006 · 任务 T-P2-02 · 验证 VER-02
// 契约：02-架构/弹幕输入契约.md §1
// 状态：骨架（选择器待 VER-02 实测后填写）

(function () {
  'use strict';

  const SERVER = 'http://127.0.0.1:8787/ingest/danmaku';

  // ===== 选择器（TODO T-P2-02：按 VER-02 实测结果填写；优先结构位置而非哈希类名） =====
  const selectors = {
    chatList: '/* TODO: 弹幕列表容器 */',
    message:  '/* TODO: 单条消息 */',
    badge:    '/* TODO: 粉丝团灯牌节点（存在=有灯牌） */',
    badgeLevel: '/* TODO: 灯牌等级文本节点 */',
    nickname: '/* TODO: 昵称节点 */',
    content:  '/* TODO: 内容节点 */',
  };

  function extract(msgEl) {
    // TODO T-P2-02：返回 { nick, badge:{name,level}|null, text } 或 null
    return null;
  }

  function send(chat) {
    GM_xmlhttpRequest({
      method: 'POST',
      url: SERVER,
      headers: { 'Content-Type': 'application/json' },
      data: JSON.stringify({ ...chat, ts: Date.now(), source: 'userscript' }),
      onload: () => {},
      onerror: () => console.warn('[舟粥电台] 本机服务未响应'),
    });
  }

  const seen = new WeakSet();
  const list = document.querySelector(selectors.chatList);
  if (!list) { console.warn('[舟粥电台] 未找到弹幕容器，选择器待更新（VER-02）'); return; }

  const io = new MutationObserver(() => {
    for (const el of list.querySelectorAll(selectors.message)) {
      if (seen.has(el)) continue;
      seen.add(el);
      const chat = extract(el);
      if (chat) send(chat);
    }
  });
  io.observe(list, { childList: true, subtree: true });
})();

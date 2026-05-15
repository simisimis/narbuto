use dioxus::prelude::*;

use crate::domain::Post;

use super::components::{FilterLinks, HeaderSection, StatusBadge, render_document};

struct SocialLink {
    label: &'static str,
    href: &'static str,
}

const PROFILE_IMAGE_SRC: &str = "/static/images/profile.jpg";

const SOCIAL_LINKS: &[SocialLink] = &[
    SocialLink {
        label: "GitHub",
        href: "https://github.com/simisimis",
    },
    SocialLink {
        label: "LinkedIn",
        href: "https://www.linkedin.com/in/simisimis/",
    },
    SocialLink {
        label: "Matrix",
        href: "https://matrix.to/#/@simisimis:matrix.org",
    },
];

pub fn render_landing_page() -> String {
    let animation_script = landing_animation_script();
    let content = dioxus_ssr::render_element(rsx! {
        div {
            class: "relative left-1/2 w-screen -translate-x-1/2 overflow-hidden",
            div {
                id: "landing-background-stage",
                class: "absolute inset-0 -z-10 bg-base-200",
                "aria-hidden": "true",
                div { class: "absolute inset-0 bg-gradient-to-b from-base-200 via-base-200/95 to-base-300/70" }
                div { class: "absolute inset-x-0 top-0 h-32 bg-gradient-to-b from-base-100/60 to-transparent" }
                div { class: "absolute inset-x-0 bottom-0 h-48 bg-gradient-to-t from-base-200 to-transparent" }
                canvas {
                    id: "landing-canvas",
                    class: "absolute inset-0 h-full w-full opacity-0 transition-opacity duration-700",
                }
                div {
                    id: "landing-canvas-mount",
                    class: "absolute inset-0",
                }
            }

            div { class: "snap-y snap-mandatory",
                section {
                    id: "landing-hero",
                    class: "relative flex snap-start items-start justify-center px-4 pb-10 text-center sm:px-6",
                    style: "min-height: clamp(24rem, calc((100vh - 4rem) * 0.7), calc(100vh - 4rem));",
                    div {
                        id: "landing-headline-shell",
                        class: "mx-auto w-full max-w-6xl pt-[22vh] sm:pt-[20vh]",
                        h1 {
                            class: "text-2xl font-black uppercase tracking-[0.22em] text-base-content md:text-3xl lg:text-4xl",
                            style: "font-family: Impact, Haettenschweiler, 'Arial Black', sans-serif;",
                            span { "Life's " }
                            span {
                                class: "inline-flex min-w-[6ch] items-center justify-center rounded-full border border-base-300 bg-base-200 px-3 py-1 align-middle tracking-normal",
                                style: "position: relative; overflow: hidden; font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Liberation Mono', 'Courier New', monospace; font-weight: 800;",
                                span {
                                    class: "inline-block",
                                    "data-word-primary": "under",
                                    "data-word-secondary": "about",
                                    "data-word-animated": "true",
                                    "under"
                                }
                            }
                            span { " construction" }
                        }
                    }
                }

                section {
                    id: "about",
                    class: "scroll-mt-24 flex min-h-[calc(100vh-4rem)] snap-start items-center px-4 py-10 sm:px-6",
                    div { class: "mx-auto w-full max-w-5xl",
                        div { class: "grid gap-8 rounded-3xl border border-base-300 bg-base-100/92 p-6 shadow-sm backdrop-blur-sm md:grid-cols-[minmax(0,1.1fr)_minmax(22rem,28rem)] md:items-center md:p-10 lg:p-12",
                            div { class: "max-w-2xl space-y-4",
                                h2 { class: "text-3xl font-semibold tracking-tight md:text-5xl", "About" }
                                p { class: "text-lg text-base-content/75",
                                    "I build infrastructure, observability, and CI/CD systems across cloud and bare-metal environments."
                                }
                                a {
                                    class: "btn btn-primary",
                                    href: "/#contact",
                                    "Contact"
                                }
                            }
                            div { class: "rounded-3xl border border-base-300 bg-base-200/70 p-4 shadow-sm",
                                img {
                                    class: "block aspect-[3/4] w-full rounded-2xl object-cover",
                                    src: PROFILE_IMAGE_SRC,
                                    alt: "Profile photo of Simonas Narbutas",
                                    loading: "lazy",
                                }
                            }
                        }
                    }
                }

                section {
                    id: "contact",
                    class: "scroll-mt-24 flex min-h-[calc(100vh-4rem)] snap-start items-center px-4 py-10 sm:px-6",
                    div { class: "mx-auto w-full max-w-5xl",
                        div { class: "rounded-3xl border border-base-300 bg-base-100/92 p-6 shadow-sm backdrop-blur-sm md:p-10 lg:p-12",
                            div { class: "max-w-2xl space-y-5",
                                h2 { class: "text-3xl font-semibold tracking-tight md:text-5xl", "Contact" }
                                p { class: "text-lg text-base-content/75",
                                    "You can find me on:"
                                }
                                nav { class: "flex flex-wrap gap-3", "aria-label": "Contact links",
                                    for link in SOCIAL_LINKS.iter() {
                                        a {
                                            class: "btn btn-outline",
                                            href: "{link.href}",
                                            target: "_blank",
                                            rel: "noreferrer noopener",
                                            "{link.label}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            script { dangerous_inner_html: "{animation_script}" }
        }
    });

    render_document("Simonas Narbutas", &content, HeaderSection::Home)
}

fn landing_animation_script() -> &'static str {
    r#"(() => {
  const stage = document.getElementById('landing-background-stage');
  const hero = document.getElementById('landing-hero');
  const canvas = document.getElementById('landing-canvas');
  const headlineShell = document.getElementById('landing-headline-shell');
  if (!stage || !hero || !canvas || !headlineShell) return;

  const context = canvas.getContext('2d', { alpha: true });
  if (!context) return;

  const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
  const animatedWord = document.querySelector('[data-word-animated="true"]');
  const shapes = [
    [[0, 0], [1, 0], [0, 1], [1, 1]],
    [[0, 0], [0, 1], [0, 2], [1, 2]],
    [[1, 0], [1, 1], [1, 2], [0, 2]],
    [[1, 0], [2, 0], [0, 1], [1, 1]],
    [[0, 0], [1, 0], [1, 1], [2, 1]],
    [[0, 0], [1, 0], [2, 0], [1, 1]],
    [[0, 0], [1, 0], [2, 0], [3, 0]],
  ];
  const colors = [
    [148, 163, 184],
    [100, 116, 139],
    [71, 85, 105],
    [59, 130, 246],
  ];

  const state = {
    ctx: context,
    pieces: [],
    width: 0,
    height: 0,
    cell: 40,
    columns: 0,
    rows: 0,
    dpr: 1,
    lastFrame: 0,
    spawnTimer: 0,
    pendingDispatches: 0,
    frameHandle: 0,
    visible: !document.hidden,
    resizeTimer: 0,
    playfieldTopRow: 0,
    floorRow: 0,
  };

  function clamp(value, min, max) {
    return Math.min(max, Math.max(min, value));
  }

  function timerStore(node) {
    if (!node._wordTimers) node._wordTimers = [];
    return node._wordTimers;
  }

  function setTrackedTimeout(node, callback, delayMs) {
    const id = window.setTimeout(callback, delayMs);
    timerStore(node).push({ kind: 'timeout', id });
    return id;
  }

  function clearWordNodeTimers(node) {
    if (!node) return;
    const timers = timerStore(node);
    for (const timer of timers) {
      window.clearTimeout(timer.id);
    }
    node._wordTimers = [];
  }

  function resetWordNode(node) {
    if (!node) return;
    clearWordNodeTimers(node);
    const primary = node.getAttribute('data-word-primary') || '';
    node.textContent = primary;
    node.style.transition = '';
    node.style.transform = '';
    node.style.opacity = '';
    node.style.display = '';
    node.style.minWidth = '';
    node.style.justifyContent = '';
  }

  function runSequenceSwap(node, primary, secondary) {
    const words = [primary, secondary];
    const stepDelayMs = 95;
    const expandMs = 170;
    const settleMs = 170;
    const holdMs = 700;
    const maxLen = Math.max(primary.length, secondary.length);

    node.textContent = '';
    node.style.display = 'inline-flex';
    node.style.minWidth = `${maxLen}ch`;
    node.style.justifyContent = 'center';

    const slots = [];
    for (let i = 0; i < maxLen; i += 1) {
      const slot = document.createElement('span');
      slot.textContent = ' ';
      slot.style.display = 'inline-block';
      slot.style.willChange = 'transform, opacity';
      node.appendChild(slot);
      slots.push(slot);
    }

    const setWord = (word) => {
      for (let i = 0; i < maxLen; i += 1) {
        const nextChar = word[i] || ' ';
        const slot = slots[i];
        slot.textContent = nextChar;
        slot.style.transform = 'scale(1)';
        slot.style.opacity = nextChar === ' ' ? '0' : '1';
      }
    };

    let activeWordIndex = 0;
    setWord(words[activeWordIndex]);

    const animateTo = (nextWordIndex) => {
      const nextWord = words[nextWordIndex];

      for (let i = 0; i < maxLen; i += 1) {
        setTrackedTimeout(node, () => {
          const slot = slots[i];
          const nextChar = nextWord[i] || ' ';
          slot.style.transition = `transform ${expandMs}ms ease, opacity ${expandMs}ms ease`;
          slot.style.transform = 'scale(1.35)';
          slot.style.opacity = '0';

          setTrackedTimeout(node, () => {
            slot.textContent = nextChar;
            slot.style.transition = 'none';
            slot.style.transform = 'scale(1.35)';
            slot.style.opacity = nextChar === ' ' ? '0' : '0.2';

            window.requestAnimationFrame(() => {
              slot.style.transition = `transform ${settleMs}ms ease, opacity ${settleMs}ms ease`;
              slot.style.transform = 'scale(1)';
              slot.style.opacity = nextChar === ' ' ? '0' : '1';
            });
          }, expandMs);
        }, i * stepDelayMs);
      }

      const cycleMs = (maxLen - 1) * stepDelayMs + expandMs + settleMs + holdMs;
      setTrackedTimeout(node, () => {
        activeWordIndex = nextWordIndex;
        animateTo((activeWordIndex + 1) % words.length);
      }, cycleMs);
    };

    setTrackedTimeout(node, () => animateTo((activeWordIndex + 1) % words.length), holdMs);
  }

  function stopWordAnimations() {
    resetWordNode(animatedWord);
  }

  function startWordAnimations() {
    stopWordAnimations();
    if (reduceMotion.matches || !animatedWord) return;

    const primary = animatedWord.getAttribute('data-word-primary');
    const secondary = animatedWord.getAttribute('data-word-secondary');
    if (!primary || !secondary) return;

    runSequenceSwap(animatedWord, primary, secondary);
  }

  function randomBetween(min, max) {
    return min + Math.random() * (max - min);
  }

  function pick(list) {
    return list[Math.floor(Math.random() * list.length)];
  }

  function pieceCells(piece, offsetX = 0, offsetY = 0) {
    return piece.shape.map(([x, y]) => [piece.x + x + offsetX, piece.y + y + offsetY]);
  }

  function canOccupy(piece, offsetX, offsetY) {
    for (const [x, y] of pieceCells(piece, offsetX, offsetY)) {
      if (x < 0 || x >= state.columns || y >= state.rows || y >= state.floorRow) {
        return false;
      }

      for (const other of state.pieces) {
        if (other === piece) continue;
        for (const [otherX, otherY] of pieceCells(other)) {
          if (x === otherX && y === otherY) {
            return false;
          }
        }
      }
    }

    return true;
  }

  function nextSpawnDelay(min = 240, max = 520) {
    state.spawnTimer = randomBetween(min, max);
  }

  function makePiece() {
    const shape = pick(shapes);
    const width = Math.max(...shape.map(([x]) => x)) + 1;
    const height = Math.max(...shape.map(([, y]) => y)) + 1;
    const maxX = Math.max(0, state.columns - width);

    return {
      shape,
      x: Math.floor(randomBetween(0, maxX + 1)),
      y: state.playfieldTopRow - height - Math.floor(randomBetween(0, 3)),
      speed: 1.9,
      progress: randomBetween(0, 0.6),
      opacity: randomBetween(0.16, 0.3),
      settled: false,
      color: pick(colors),
    };
  }

  function spawnPiece() {
    for (let attempt = 0; attempt < 12; attempt += 1) {
      const piece = makePiece();
      if (canOccupy(piece, 0, 0)) {
        state.pieces.push(piece);
        state.pendingDispatches = Math.max(0, state.pendingDispatches - 1);
        return true;
      }
    }

    return false;
  }

  function resizeScene() {
    const rect = stage.getBoundingClientRect();
    const heroRect = hero.getBoundingClientRect();
    state.width = Math.max(1, Math.round(rect.width));
    state.height = Math.max(1, Math.round(rect.height));
    state.dpr = Math.min(window.devicePixelRatio || 1, 1.75);
    state.cell = clamp(Math.round(state.width / 18), 32, 56);
    state.columns = Math.max(8, Math.ceil(state.width / state.cell));
    state.rows = Math.max(18, Math.ceil(state.height / state.cell) + 2);

    const topPx = 0;
    const floorPx = clamp(heroRect.height * 0.48, state.cell * 10, heroRect.height - state.cell * 2);
    state.playfieldTopRow = Math.max(0, Math.floor(topPx / state.cell));
    state.floorRow = Math.max(state.playfieldTopRow + 10, Math.floor(floorPx / state.cell));

    const headlineRect = headlineShell.getBoundingClientRect();
    const headlineHeight = headlineRect.height || state.cell * 2;
    const headlineMidpoint = (floorPx - headlineHeight) / 2;
    const headlineTop = clamp(headlineMidpoint, state.cell, heroRect.height * 0.34);
    headlineShell.style.paddingTop = `${headlineTop}px`;

    canvas.width = Math.round(state.width * state.dpr);
    canvas.height = Math.round(state.height * state.dpr);
    canvas.style.width = `${state.width}px`;
    canvas.style.height = `${state.height}px`;
    state.ctx.setTransform(state.dpr, 0, 0, state.dpr, 0, 0);
    state.pieces = [];
    state.pendingDispatches = 20;
    nextSpawnDelay(120, 260);
  }

  function updatePieces(deltaMs) {
    state.spawnTimer -= deltaMs;
    if (state.pendingDispatches > 0 && state.spawnTimer <= 0) {
      const spawned = spawnPiece();
      nextSpawnDelay(spawned ? 240 : 180, spawned ? 520 : 320);
    }

    for (const piece of state.pieces) {
      const canFall = canOccupy(piece, 0, 1);

      if (canFall) {
        piece.progress += (deltaMs / 1000) * piece.speed;

        while (piece.progress >= 1 && canOccupy(piece, 0, 1)) {
          piece.y += 1;
          piece.progress -= 1;
        }
      } else {
        piece.progress = 0;
        if (!piece.settled) {
          piece.settled = true;
          state.pendingDispatches += 1;
        }
      }
    }
  }

  function drawCell(x, y, size, color, alpha) {
    const inset = Math.max(2, size * 0.08);
    const radius = Math.max(4, size * 0.12);
    const drawX = x + inset;
    const drawY = y + inset;
    const drawSize = size - inset * 2;

    state.ctx.fillStyle = `rgba(${color[0]}, ${color[1]}, ${color[2]}, ${alpha})`;
    state.ctx.strokeStyle = `rgba(255, 255, 255, ${alpha * 0.18})`;
    state.ctx.lineWidth = 1;
    state.ctx.beginPath();
    state.ctx.roundRect(drawX, drawY, drawSize, drawSize, radius);
    state.ctx.fill();
    state.ctx.stroke();
  }

  function drawFloor() {
    const floorY = state.floorRow * state.cell;
    for (let column = 0; column < state.columns; column += 1) {
      drawCell(column * state.cell, floorY, state.cell, colors[column % colors.length], 0.22);
    }
  }

  function drawPieces() {
    const topClip = state.playfieldTopRow * state.cell;
    const bottomClip = state.floorRow * state.cell;
    state.ctx.clearRect(0, 0, state.width, state.height);
    drawFloor();

    for (const piece of state.pieces) {
      const falling = canOccupy(piece, 0, 1);
      const offsetY = falling ? piece.progress : 0;

      for (const [x, y] of piece.shape) {
        const drawX = (piece.x + x) * state.cell;
        const drawY = (piece.y + y + offsetY) * state.cell;
        if (drawY + state.cell < topClip || drawY >= bottomClip) continue;
        drawCell(drawX, drawY, state.cell, piece.color, piece.opacity);
      }
    }
  }

  function frame(time) {
    if (!state.visible || reduceMotion.matches) return;
    if (!state.lastFrame) state.lastFrame = time;
    const deltaMs = Math.min(48, time - state.lastFrame);
    state.lastFrame = time;

    updatePieces(deltaMs);
    drawPieces();
    state.frameHandle = window.requestAnimationFrame(frame);
  }

  function stopAnimation() {
    if (state.frameHandle) {
      window.cancelAnimationFrame(state.frameHandle);
      state.frameHandle = 0;
    }
    state.lastFrame = 0;
  }

  function startAnimation() {
    if (reduceMotion.matches || !state.visible || state.frameHandle) return;
    canvas.style.opacity = '1';
    state.frameHandle = window.requestAnimationFrame(frame);
  }

  function applyMotionPreference() {
    if (reduceMotion.matches) {
      stopAnimation();
      stopWordAnimations();
      canvas.style.opacity = '0';
      state.ctx.clearRect(0, 0, state.width, state.height);
    } else {
      resizeScene();
      startAnimation();
      startWordAnimations();
    }
  }

  function queueResize() {
    window.clearTimeout(state.resizeTimer);
    state.resizeTimer = window.setTimeout(() => {
      resizeScene();
      drawPieces();
    }, 120);
  }

  document.addEventListener('visibilitychange', () => {
    state.visible = !document.hidden;
    if (state.visible) {
      startAnimation();
    } else {
      stopAnimation();
    }
  });

  window.addEventListener('resize', queueResize, { passive: true });
  if (typeof reduceMotion.addEventListener === 'function') {
    reduceMotion.addEventListener('change', applyMotionPreference);
  } else if (typeof reduceMotion.addListener === 'function') {
    reduceMotion.addListener(applyMotionPreference);
  }

  resizeScene();
  applyMotionPreference();
})();"#
}

pub fn render_journal_list_page(
    all_posts: &[Post],
    posts: &[Post],
    repository: &str,
    selected_tag: Option<&str>,
) -> String {
    if all_posts.is_empty() {
        let content = dioxus_ssr::render_element(rsx! {
            section { class: "hero min-h-[30vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
                div { class: "max-w-2xl space-y-4",
                    p { class: "badge badge-outline", "Journal" }
                    h1 { class: "text-4xl font-bold tracking-tight", "Posts are coming soon" }
                    p { "Content sync is still warming up. Please check back in a moment." }
                }
            }
        });

        return render_document("Journal", &content, HeaderSection::Journal);
    }

    let tags = collect_filter_tags(all_posts);
    let selected_tag_owned = selected_tag.map(str::to_string);
    let selected_tag_for_empty = selected_tag.unwrap_or("").to_string();
    // Reuse the same configured repository value used by content syncing.
    let source_repository_url = github_repository_url(repository);

    let content = dioxus_ssr::render_element(rsx! {
        section { class: "hero min-h-[26vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
            div { class: "max-w-2xl space-y-4",
                p { class: "badge badge-outline", "Journal" }
                h1 { class: "text-4xl font-bold tracking-tight", "My after school journeys" }
                p {
                    "Journal posts are pulled from "
                    a {
                        class: "link link-hover",
                        href: "{source_repository_url}",
                        target: "_blank",
                        rel: "noreferrer noopener",
                        "this GitHub repository"
                    }
                    "."
                }
                if let Some(tag) = selected_tag_owned.as_deref() {
                    p { class: "text-sm",
                        "Filtering by tag: "
                        code { "{tag}" }
                    }
                }
            }
        }

        FilterLinks { tags: tags.clone(), selected_tag: selected_tag_owned.clone() }

        section { class: "mt-4 grid gap-4",
            if posts.is_empty() {
                article { class: "card border border-base-300 bg-base-100 shadow-sm",
                    div { class: "card-body gap-3",
                        h2 { class: "card-title", "No posts for this filter" }
                        p {
                            "Filtering by tag "
                            code { "{selected_tag_for_empty}" }
                            " returned no results."
                        }
                        div { class: "card-actions",
                            a { class: "btn btn-sm btn-primary", href: "/journal", "Clear filter" }
                        }
                    }
                }
            } else {
                for post in posts {
                    article { class: "card border border-base-300 bg-base-100 shadow-sm",
                        div { class: "card-body gap-3",
                            p { class: "text-sm", "{post.metadata.date}" }
                            h2 { class: "card-title text-2xl",
                                a {
                                    class: "link link-hover",
                                    href: format!("/journal/{}", post.metadata.slug),
                                    "{post.metadata.title}"
                                }
                            }
                            p { "{post.metadata.summary}" }
                            div { class: "flex flex-wrap items-center gap-2",
                                StatusBadge { status: post.metadata.status.as_str().to_string() }
                                for tag in &post.metadata.tags {
                                    span { class: "badge badge-outline", "{tag}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    render_document("Journal", &content, HeaderSection::Journal)
}

pub fn render_journal_post_page(post: Option<&Post>, slug: &str) -> String {
    match post {
        Some(post) => {
            let content = dioxus_ssr::render_element(rsx! {
                section { class: "hero min-h-[24vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
                    div { class: "max-w-2xl space-y-4",
                        p { class: "text-sm", "{post.metadata.date}" }
                        h1 { class: "text-4xl font-bold tracking-tight", "{post.metadata.title}" }
                        p { "{post.metadata.summary}" }
                        div { class: "flex flex-wrap items-center gap-2",
                            StatusBadge { status: post.metadata.status.as_str().to_string() }
                            for tag in &post.metadata.tags {
                                span { class: "badge badge-outline", "{tag}" }
                            }
                        }
                    }
                }
                article { class: "card mt-4 border border-base-300 bg-base-100 shadow-sm",
                    div { class: "card-body journal-content", dangerous_inner_html: "{post.body_html}" }
                }
            });

            render_document(
                &format!("Journal · {}", post.metadata.title),
                &content,
                HeaderSection::Journal,
            )
        }
        None => {
            let content = dioxus_ssr::render_element(rsx! {
                section { class: "hero min-h-[24vh] place-items-start rounded-2xl border border-base-300 bg-base-100 p-8 shadow-sm",
                    div { class: "max-w-2xl space-y-4",
                        p { class: "badge badge-outline", "Journal" }
                        h1 { class: "text-4xl font-bold tracking-tight", "Post not found" }
                        p {
                            "No post exists for slug "
                            code { "{slug}" }
                            "."
                        }
                    }
                }
            });

            render_document("Journal · Not found", &content, HeaderSection::Journal)
        }
    }
}

fn collect_filter_tags(posts: &[Post]) -> Vec<String> {
    let mut tags = vec!["nix".to_string(), "k8s".to_string(), "iot".to_string()];

    for post in posts {
        for tag in &post.metadata.tags {
            let tag = tag.trim().to_ascii_lowercase();
            if !tag.is_empty() && !tags.contains(&tag) {
                tags.push(tag);
            }
        }
    }

    tags.sort();
    tags
}

fn github_repository_url(repository: &str) -> String {
    format!("https://github.com/{}", repository.trim_matches('/'))
}

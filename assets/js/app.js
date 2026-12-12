/* ------------------------------------------------------------------ */
/*  Nymo AI — vanilla HTML/CSS/JS                                       */
/*  Splash → adaptive chat. No build step, no dependencies.            */
/* ------------------------------------------------------------------ */
(() => {
  'use strict';

  const app = document.getElementById('app');
  const messages = document.getElementById('messages');
  const composer = document.getElementById('composer');
  const input = document.getElementById('queryInput');
  const sendBtn = document.getElementById('sendBtn');
  const micBtn = document.getElementById('micBtn');
  const plusBtn = document.getElementById('plusBtn');
  const jumpBtn = document.getElementById('jumpBtn');
  const toast = document.getElementById('toast');

  const isSpeechSupported =
    typeof window.SpeechRecognition !== 'undefined' ||
    typeof window.webkitSpeechRecognition !== 'undefined';

  const state = {
    chatMode: false,
    sending: false,
    listening: false,
    recognition: null,
    toastTimer: null,
    lastMicNoticeAt: 0,
    lastPlusNoticeAt: 0,
  };

  /* ---------- helpers ---------- */

  const scrollToBottom = () => {
    messages.scrollTop = messages.scrollHeight;
    updateJumpButton();
  };

  const updateJumpButton = () => {
    const distance = messages.scrollHeight - messages.scrollTop - messages.clientHeight;
    jumpBtn.hidden = distance <= 24;
  };

  const showToast = (text, duration = 2600) => {
    toast.textContent = text;
    toast.hidden = false;
    requestAnimationFrame(() => toast.classList.add('is-visible'));
    clearTimeout(state.toastTimer);
    state.toastTimer = setTimeout(() => {
      toast.classList.remove('is-visible');
      setTimeout(() => {
        toast.hidden = true;
      }, 220);
    }, duration);
  };

  const ensureChatMode = () => {
    if (state.chatMode) return;
    state.chatMode = true;
    app.classList.remove('is-splash');
    app.classList.add('is-chat');
    input.placeholder = 'Pergunte mais…';
  };

  /* ---------- message rendering ---------- */

  const buildMessage = (role) => {
    const wrapper = document.createElement('div');
    wrapper.className = `message message--${role}`;
    wrapper.setAttribute('role', 'group');
    wrapper.setAttribute(
      'aria-label',
      role === 'user' ? 'Sua mensagem' : 'Resposta do Nymo'
    );
    const bubble = document.createElement('div');
    bubble.className = 'bubble';
    wrapper.appendChild(bubble);
    messages.appendChild(wrapper);
    return { wrapper, bubble };
  };

  const appendUserMessage = (text) => {
    const { bubble } = buildMessage('user');
    bubble.textContent = text;
    scrollToBottom();
  };

  const showTyping = () => {
    const { wrapper, bubble } = buildMessage('assistant');
    bubble.innerHTML = '<span class="typing" aria-label="Digitando…"><span></span><span></span><span></span></span>';
    scrollToBottom();
    return wrapper;
  };

  const replaceTyping = (wrapper, text) => {
    const bubble = wrapper.querySelector('.bubble');
    bubble.textContent = text;
    wrapper.removeAttribute('aria-hidden');
    scrollToBottom();
  };

  /* ---------- sending ---------- */

  const syncSendButton = () => {
    const hasText = input.value.trim().length > 0;
    sendBtn.disabled = !hasText;
    sendBtn.classList.toggle('is-disabled', !hasText);
    sendBtn.setAttribute('aria-disabled', String(!hasText));
  };

  const onSubmit = (event) => {
    event.preventDefault();
    if (state.sending) return;

    const query = input.value.trim();
    if (!query) return;

    ensureChatMode();
    appendUserMessage(query);

    state.sending = true;
    input.value = '';
    syncSendButton();
    input.focus({ preventScroll: true });

    const typingWrapper = showTyping();

    // Demo assistant: honest, canned feedback — no backend is connected yet.
    const reply =
      `Modo de demonstração — o backend ainda não está conectado. Recebi sua pergunta: “${query}”`;

    setTimeout(() => {
      replaceTyping(typingWrapper, reply);
      state.sending = false;
      input.focus({ preventScroll: true });
    }, 1100);
  };

  /* ---------- microphone ---------- */

  const resetListeningState = () => {
    state.listening = false;
    micBtn.setAttribute('aria-pressed', 'false');
    micBtn.classList.remove('is-listening');
  };

  const stopListening = () => {
    if (state.recognition) {
      try {
        state.recognition.stop();
      } catch (error) {
        /* already stopped */
      }
      state.recognition = null;
    }
    resetListeningState();
  };

  const toggleMic = () => {
    if (!isSpeechSupported) {
      const now = Date.now();
      if (now - state.lastMicNoticeAt > 3500) {
        state.lastMicNoticeAt = now;
        showToast('Reconhecimento de voz não é suportado neste navegador.');
      }
      return;
    }

    if (state.listening) {
      stopListening();
      return;
    }

    const Recognition = window.SpeechRecognition || window.webkitSpeechRecognition;
    const recognition = new Recognition();
    recognition.lang = 'pt-BR';
    recognition.continuous = false;
    recognition.interimResults = true;

    recognition.onstart = () => {
      state.listening = true;
      micBtn.setAttribute('aria-pressed', 'true');
      micBtn.classList.add('is-listening');
      showToast('Ouvindo… fale agora.', 1800);
    };

    recognition.onresult = (event) => {
      let transcript = '';
      for (let i = 0; i < event.results.length; i++) {
        transcript += event.results[i][0].transcript;
      }
      input.value = transcript;
      syncSendButton();
    };

    recognition.onerror = () => {
      stopListening();
      showToast('Não consegui ouvir. Tente novamente.');
    };

    recognition.onend = () => {
      stopListening();
    };

    state.recognition = recognition;
    try {
      recognition.start();
    } catch (error) {
      stopListening();
      showToast('Não consegui iniciar a voz. Tente novamente.');
    }
  };

  /* ---------- attach (honest demo) ---------- */

  const togglePlus = () => {
    const now = Date.now();
    if (now - state.lastPlusNoticeAt > 3500) {
      state.lastPlusNoticeAt = now;
      showToast('Anexos ainda não estão disponíveis no modo de demonstração.');
    }
  };

  /* ---------- events ---------- */

  input.addEventListener('input', syncSendButton);
  input.addEventListener('focus', () => {
    syncSendButton();
  });

  composer.addEventListener('submit', onSubmit);
  micBtn.addEventListener('click', toggleMic);
  plusBtn.addEventListener('click', togglePlus);
  jumpBtn.addEventListener('click', () => scrollToBottom());
  messages.addEventListener('scroll', updateJumpButton);

  window.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && state.listening) stopListening();
  });

  window.addEventListener('beforeunload', () => {
    if (state.listening) stopListening();
  });

  syncSendButton();
})();

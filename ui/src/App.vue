<script setup lang="ts">
import { ref, onMounted } from 'vue'
import {
  FreenetWsApi,
  ContractKey,
  GetRequest,
  SubscribeRequest,
  UpdateRequest,
  UpdateData,
  UpdateDataType,
  DeltaUpdate,
  type ResponseHandler,
} from '@freenetorg/freenet-stdlib'

import type { GuestBook } from './generated/GuestBook'
import { MAX_USERNAME_LEN } from './generated/constants'
import { MAX_CONTENT_LEN } from './generated/constants'

const instanceKey = ContractKey.fromInstanceId(import.meta.env.VITE_CONTRACT_KEY)
let contract_key: ContractKey | null = null
let summary: number[] = []

const status = ref('connecting…')
const guest_book = ref<GuestBook | null>(null)
const username = ref('')
const message_draft = ref('')

const text_decoder = new TextDecoder()
const text_encoder = new TextEncoder()

let api: FreenetWsApi

async function load() {
  const res = await api.get(new GetRequest(instanceKey, false))
  contract_key = res.key
  summary = res.state
  guest_book.value = JSON.parse(text_decoder.decode(new Uint8Array(res.state))) as GuestBook
}

async function send() {
  if (!contract_key || !contract_key.codePart()) {
    status.value = "no code hash yet, so the update can't be sent"
    return
  }
  try {
    const delta: GuestBook = {
      messages: [
        {
          sender: { username: username.value },
          content: message_draft.value,
          created_at: Date.now(),
        },
      ],
    }
    const delta_bytes = Array.from(text_encoder.encode(JSON.stringify(delta)))
    await api.update(
      new UpdateRequest(
        contract_key,
        new UpdateData(UpdateDataType.DeltaUpdate, new DeltaUpdate(delta_bytes)),
      ),
    )
  } catch (e) {
    status.value = 'update failed: ' + String(e)
  }
}

const handler: ResponseHandler = {
  onOpen: async () => {
    status.value = 'connected'
    try {
      await load()
      if (contract_key) await api.subscribe(new SubscribeRequest(contract_key, summary))
    } catch (e) {
      status.value = 'load failed: ' + String(e)
    }
  },
  onContractUpdateNotification: () => {
    load().catch((e) => (status.value = 'reload failed: ' + String(e)))
  },
  onContractNotFound: () => (status.value = 'contract not found'),
  onErr: (error) => (status.value = 'error: ' + error.cause),
  onClose: (code, reason) => (status.value = `closed (${code}) ${reason}`),
  onContractGet: () => {},
  onContractPut: () => {},
  onContractUpdate: () => {},
  onDelegateResponse: () => {},
}

onMounted(() => {
  const protocol = location.protocol === 'https:' ? 'wss' : 'ws'
  const url = new URL(`${protocol}://${location.host}/v1/contract/command`)

  // The empty token stops the library from reading cookies, which Freenet's sandbox forbids
  api = new FreenetWsApi(url, handler, '')
})
</script>

<template>
  <main>
    <h1>Welcome to my personal guestbook</h1>
    <p>
      This website is a P2P decentralized guestbook hosted on
      <a href="https://freenet.org" target="_blank">Freenet</a>.
    </p>
    <p>
      Go to my
      <a href="/v1/contract/web/BQ1iZ75gvQUs69ZASMznK5tPZeG3JCSCrZh1rjX6mu39/" target="_blank"
        >personal website
      </a>
    </p>

    <p>Status: {{ status }}</p>

    <form @submit.prevent="send">
      <div>
        <label for="username">Username: </label>
        <input
          id="username"
          v-model="username"
          :maxlength="MAX_USERNAME_LEN"
          placeholder="Username"
          required
        />
      </div>
      <div>
        <label for="message">Message: </label>
        <input
          id="message"
          v-model="message_draft"
          :maxlength="MAX_CONTENT_LEN"
          placeholder="Message"
          required
        />
      </div>
      <div>
        <button>Send</button>
      </div>
    </form>

    <p v-if="!guest_book">Loading...</p>
    <p v-else-if="guest_book.messages.length === 0">No messages yet.</p>
    <ul v-else>
      <li
        v-for="message in guest_book.messages"
        :key="`${message.created_at}-${message.sender.username}-${message.content}`"
      >
        <strong>{{ message.sender.username }}: </strong>
        <small>{{ new Date(message.created_at).toLocaleString() }}</small>
        <p>{{ message.content }}</p>
      </li>
    </ul>
  </main>
</template>

<style scooped>
body {
  max-width: 50rem;
  margin: 3rem auto;
  padding: 0 1rem;
  color: #222;
  background: #fdfcf8;
}
</style>

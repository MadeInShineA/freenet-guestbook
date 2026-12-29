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

const instanceKey = ContractKey.fromInstanceId(import.meta.env.VITE_CONTRACT_KEY)
let key: ContractKey | null = null

const status = ref('connecting…')
const text = ref('')
const draft = ref('')

const enc = new TextEncoder()
const dec = new TextDecoder()

let api: FreenetWsApi

async function load() {
  const res = await api.get(new GetRequest(instanceKey, false))
  key = res.key
  text.value = dec.decode(new Uint8Array(res.state))
}

async function send() {
  if (!key || !key.codePart()) {
    status.value = "no code hash yet, so the update can't be sent"
    return
  }
  try {
    const bytes = Array.from(enc.encode(draft.value))
    await api.update(
      new UpdateRequest(key, new UpdateData(UpdateDataType.DeltaUpdate, new DeltaUpdate(bytes))),
    )
    draft.value = ''
  } catch (e) {
    status.value = 'update failed: ' + String(e)
  }
}

const handler: ResponseHandler = {
  onOpen: async () => {
    status.value = 'connected'
    try {
      await load()
      if (key) await api.subscribe(new SubscribeRequest(key))
    } catch (e) {
      status.value = 'load failed: ' + String(e)
    }
  },
  // Someone (this page, fdev, another tab) changed the state: fetch it again.
  onContractUpdateNotification: () => {
    load().catch((e) => (status.value = 'reload failed: ' + String(e)))
  },
  onContractNotFound: () => (status.value = 'contract not found'),
  onErr: (e) => (status.value = 'error: ' + e.cause),
  onClose: (code, reason) => (status.value = `closed (${code}) ${reason}`),
  onContractGet: () => {},
  onContractPut: () => {},
  onContractUpdate: () => {},
  onDelegateResponse: () => {},
}

onMounted(() => {
  api = new FreenetWsApi(new URL('ws://127.0.0.1:7509/v1/contract/command'), handler)
})
</script>

<template>
  <main>
    <p>Status: {{ status }}</p>
    <h1>{{ text }}</h1>
    <form @submit.prevent="send">
      <input v-model="draft" placeholder="New text" />
      <button>Update</button>
    </form>
  </main>
</template>

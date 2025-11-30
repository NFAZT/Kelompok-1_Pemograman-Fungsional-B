<script setup lang="ts">
import { onMounted, ref } from 'vue'
import AdminLayout from '../components/AdminLayout.vue'

interface Member {
  id: number
  name: string
  email: string
  joined_at: string
}

const members = ref<Member[]>([])
const loading = ref(false)
const error = ref<string | null>(null)

const showAddForm = ref(false)
const newMemberName = ref('')
const newMemberEmail = ref('')
const saving = ref(false)
const searchQuery = ref('')

async function loadMembers() {
  loading.value = true
  error.value = null
  try {
    const res = await fetch('http://127.0.0.1:8000/members')
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const data: Member[] = await res.json()
    members.value = data
  } catch (e: any) {
    error.value = e.message ?? 'Gagal memuat data anggota'
  } finally {
    loading.value = false
  }
}

async function addMember() {
  if (!newMemberName.value.trim() || !newMemberEmail.value.trim()) {
    error.value = 'Nama dan email wajib diisi'
    return
  }

  saving.value = true
  error.value = null

  try {
    const res = await fetch('http://127.0.0.1:8000/members', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        name: newMemberName.value,
        email: newMemberEmail.value,
      }),
    })
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const created: Member = await res.json()

    members.value.push(created)

    newMemberName.value = ''
    newMemberEmail.value = ''
    showAddForm.value = false
  } catch (e: any) {
    error.value = e.message ?? 'Gagal menambah anggota'
  } finally {
    saving.value = false
  }
}

async function deleteMember(id: number) {
  const ok = confirm(`Yakin hapus anggota dengan ID ${id}?`)
  if (!ok) return

  try {
    const res = await fetch(`http://127.0.0.1:8000/members/${id}`, {
      method: 'DELETE',
    })
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const success: boolean = await res.json()
    if (success) {
      members.value = members.value.filter((m) => m.id !== id)
    } else {
      alert('Anggota tidak ditemukan atau gagal dihapus')
    }
  } catch (e: any) {
    error.value = e.message ?? 'Gagal menghapus anggota'
  }
}

function filteredMembers() {
  const q = searchQuery.value.toLowerCase()
  if (!q) return members.value
  return members.value.filter(
    (m) =>
      m.name.toLowerCase().includes(q) ||
      m.email.toLowerCase().includes(q),
  )
}

function formatDate(dt: string): string {
  if (!dt) return '-'
  const d = new Date(dt)
  if (isNaN(d.getTime())) return dt
  return d.toLocaleDateString('id-ID')
}

onMounted(() => {
  loadMembers()
})
</script>

<template>
  <AdminLayout title="Members">
    <div class="min-h-full bg-gray-50 px-8 py-6 space-y-6">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-xl font-semibold text-gray-900">Anggota</h2>
          <p class="text-sm text-gray-500">
            Kelola data anggota Sudut Buku
          </p>
        </div>
        <button
          class="px-4 py-2 text-sm font-medium rounded-full bg-indigo-600 text-white hover:bg-indigo-700 shadow-sm"
          @click="showAddForm = true"
        >
          + Tambah Anggota
        </button>
      </div>

      <section
        class="bg-white rounded-2xl border border-gray-200 shadow-sm px-6 py-3"
      >
        <div class="flex items-center justify-between gap-3">
          <span class="text-sm font-semibold text-gray-900">Pencarian</span>
          <input
            v-model="searchQuery"
            type="text"
            placeholder="Cari nama atau email..."
            class="w-full max-w-xs border border-gray-200 rounded-lg px-3 py-2 text-xs bg-gray-50 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500"
          />
        </div>
      </section>

      <p v-if="error" class="text-sm text-red-600">{{ error }}</p>

      <section
        class="bg-white rounded-2xl border border-gray-200 shadow-sm overflow-hidden"
      >
        <div
          class="px-6 py-3 border-b border-gray-200 flex justify-between items-center"
        >
          <span class="text-sm font-semibold text-gray-900">
            Data Anggota
          </span>
          <span class="text-xs text-gray-500">
            {{ filteredMembers().length }} anggota
          </span>
        </div>

        <table class="w-full text-xs text-left">
          <thead class="bg-gray-50 text-gray-600">
            <tr>
              <th class="px-4 py-2 font-medium">ID</th>
              <th class="px-4 py-2 font-medium">Nama</th>
              <th class="px-4 py-2 font-medium">Email</th>
              <th class="px-4 py-2 font-medium">Bergabung pada</th>
              <th class="px-4 py-2 font-medium text-right">Aksi</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-100">
            <tr
              v-for="member in filteredMembers()"
              :key="member.id"
              class="hover:bg-gray-50"
            >
              <td class="px-4 py-2 text-gray-500">{{ member.id }}</td>
              <td class="px-4 py-2 font-medium text-gray-900">
                {{ member.name }}
              </td>
              <td class="px-4 py-2 text-gray-700">
                {{ member.email }}
              </td>
              <td class="px-4 py-2 text-gray-700">
                {{ formatDate(member.joined_at) }}
              </td>
              <td class="px-4 py-2 text-right">
                <button
                  class="inline-flex px-3 py-1.5 text-[11px] rounded-full bg-red-600 text-white hover:bg-red-700"
                  @click="deleteMember(member.id)"
                >
                  Hapus
                </button>
              </td>
            </tr>

            <tr v-if="!loading && filteredMembers().length === 0">
              <td
                colspan="5"
                class="px-4 py-4 text-center text-gray-500 text-xs"
              >
                Tidak ada anggota yang cocok.
              </td>
            </tr>
          </tbody>
        </table>
      </section>

      <div
        v-if="showAddForm"
        class="fixed inset-0 bg-black/30 flex items-center justify-center z-50"
      >
        <div
          class="bg-white rounded-2xl shadow-xl w-full max-w-md p-6 space-y-4"
        >
          <h3 class="text-sm font-semibold text-gray-900">
            Tambah Anggota Baru
          </h3>

          <div class="space-y-3 text-xs">
            <div>
              <label class="block mb-1 text-gray-700">Nama</label>
              <input
                v-model="newMemberName"
                type="text"
                class="w-full border border-gray-200 rounded-lg px-3 py-2"
              />
            </div>
            <div>
              <label class="block mb-1 text-gray-700">Email</label>
              <input
                v-model="newMemberEmail"
                type="email"
                class="w-full border border-gray-200 rounded-lg px-3 py-2"
              />
            </div>
          </div>

          <div class="flex justify-end gap-2 mt-2">
            <button
              class="px-3 py-1.5 text-xs rounded-full border border-gray-300 text-gray-700"
              @click="showAddForm = false"
              :disabled="saving"
            >
              Batal
            </button>
            <button
              class="px-4 py-1.5 text-xs rounded-full bg-indigo-600 text-white hover:bg-indigo-700 disabled:opacity-50"
              @click="addMember"
              :disabled="saving"
            >
              {{ saving ? 'Menyimpan...' : 'Simpan' }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </AdminLayout>
</template>
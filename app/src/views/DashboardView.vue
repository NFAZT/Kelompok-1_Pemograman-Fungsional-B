<script setup lang="ts">
import { onMounted, ref, computed } from 'vue'
import AdminLayout from '../components/AdminLayout.vue'

interface Book {
  id: number
  title: string
}
interface Member {
  id: number
  name: string
}
interface Loan {
  id: number
  book_id: number
  member_id: number
  borrowed_at: string
  due_at: string
  returned_at: string | null
}

const books = ref<Book[]>([])
const members = ref<Member[]>([])
const loans = ref<Loan[]>([])
const loading = ref(false)
const error = ref<string | null>(null)

async function loadSummary() {
  loading.value = true
  error.value = null
  try {
    const [bRes, mRes, lRes] = await Promise.all([
      fetch('http://127.0.0.1:8000/books'),
      fetch('http://127.0.0.1:8000/members'),
      fetch('http://127.0.0.1:8000/loans'),
    ])
    if (!bRes.ok) throw new Error('Gagal load books')
    if (!mRes.ok) throw new Error('Gagal load members')
    if (!lRes.ok) throw new Error('Gagal load loans')
    books.value = await bRes.json()
    members.value = await mRes.json()
    loans.value = await lRes.json()
  } catch (e: any) {
    error.value = e.message ?? 'Gagal memuat data ringkasan'
  } finally {
    loading.value = false
  }
}

const totalBooks = computed(() => books.value.length)
const totalMembers = computed(() => members.value.length)
const activeLoans = computed(() => loans.value.filter(l => !l.returned_at))
const activeLoansCount = computed(() => activeLoans.value.length)
const lateLoansCount = computed(() => {
  const now = new Date()
  return activeLoans.value.filter(l => new Date(l.due_at) < now).length
})
const latestLoans = computed(() =>
  [...loans.value]
    .sort(
      (a, b) =>
        new Date(b.borrowed_at).getTime() -
        new Date(a.borrowed_at).getTime(),
    )
    .slice(0, 4),
)

function bookTitle(id: number) {
  return books.value.find(b => b.id === id)?.title ?? `#${id}`
}
function memberName(id: number) {
  return members.value.find(m => m.id === id)?.name ?? `#${id}`
}
function formatDate(dateStr: string) {
  const d = new Date(dateStr)
  if (Number.isNaN(d.getTime())) return '-'
  return d.toLocaleDateString('id-ID')
}

onMounted(loadSummary)
</script>

<template>
  <AdminLayout title="Dashboard">
    <div class="min-h-full bg-gray-50 px-8 py-6 space-y-6">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-xl font-semibold text-gray-900">Dashboard</h2>
          <p class="text-sm text-gray-500">
            Ringkasan aktivitas di Sudut Buku
          </p>
        </div>
        <button
          class="px-4 py-2 text-sm font-medium rounded-full bg-indigo-600 text-white hover:bg-indigo-700 shadow-sm"
          @click="loadSummary"
          :disabled="loading"
        >
          {{ loading ? 'Memuat...' : 'Refresh' }}
        </button>
      </div>

      <p v-if="error" class="text-sm text-red-600">{{ error }}</p>

      <section class="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <div class="bg-white rounded-2xl border border-gray-200 shadow-sm px-6 py-4">
          <p class="text-xs text-gray-500">Total Buku</p>
          <p class="mt-1 text-2xl font-bold text-gray-900">{{ totalBooks }}</p>
          <p class="mt-1 text-[11px] text-gray-500">Koleksi lengkap</p>
        </div>
        <div class="bg-white rounded-2xl border border-gray-200 shadow-sm px-6 py-4">
          <p class="text-xs text-gray-500">Total Anggota</p>
          <p class="mt-1 text-2xl font-bold text-gray-900">{{ totalMembers }}</p>
          <p class="mt-1 text-[11px] text-gray-500">Anggota aktif</p>
        </div>
        <div class="bg-white rounded-2xl border border-gray-200 shadow-sm px-6 py-4">
          <p class="text-xs text-gray-500">Buku Dipinjam</p>
          <p class="mt-1 text-2xl font-bold text-gray-900">{{ activeLoansCount }}</p>
          <p class="mt-1 text-[11px] text-gray-500">Sedang dipinjam</p>
        </div>
        <div class="bg-white rounded-2xl border border-gray-200 shadow-sm px-6 py-4">
          <p class="text-xs text-gray-500">Peminjaman Terlambat</p>
          <p class="mt-1 text-2xl font-bold text-red-600">{{ lateLoansCount }}</p>
          <p class="mt-1 text-[11px] text-gray-500">Perlu diperhatikan</p>
        </div>
      </section>

      <section
        class="bg-white rounded-2xl border border-gray-200 shadow-sm px-6 py-4"
      >
        <h3 class="text-sm font-semibold text-gray-900">
          Peminjaman Terbaru
        </h3>

        <table class="mt-3 w-full text-xs text-left">
          <thead class="bg-gray-50 text-gray-600">
            <tr>
              <th class="px-4 py-2 font-medium">Buku</th>
              <th class="px-4 py-2 font-medium">Anggota</th>
              <th class="px-4 py-2 font-medium">Tanggal Pinjam</th>
              <th class="px-4 py-2 font-medium">Jatuh Tempo</th>
              <th class="px-4 py-2 font-medium">Status</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-100">
            <tr
              v-for="loan in latestLoans"
              :key="loan.id"
              class="hover:bg-gray-50"
            >
              <td class="px-4 py-2 font-medium text-gray-900">
                {{ bookTitle(loan.book_id) }}
              </td>
              <td class="px-4 py-2 text-gray-700">
                {{ memberName(loan.member_id) }}
              </td>
              <td class="px-4 py-2 text-gray-700">
                {{ formatDate(loan.borrowed_at) }}
              </td>
              <td class="px-4 py-2 text-gray-700">
                {{ formatDate(loan.due_at) }}
              </td>
              <td class="px-4 py-2">
                <span
                  class="inline-flex px-3 py-1 rounded-full text-[11px] font-semibold"
                  :class="loan.returned_at
                    ? 'bg-emerald-50 text-emerald-700'
                    : 'bg-orange-50 text-orange-700'"
                >
                  {{ loan.returned_at ? 'Dikembalikan' : 'Dipinjam' }}
                </span>
              </td>
            </tr>

            <tr v-if="!loading && latestLoans.length === 0">
              <td
                colspan="5"
                class="px-4 py-4 text-center text-gray-500 text-xs"
              >
                Belum ada data peminjaman.
              </td>
            </tr>
          </tbody>
        </table>
      </section>
    </div>
  </AdminLayout>
</template>
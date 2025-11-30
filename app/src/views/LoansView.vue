<script setup lang="ts">
import { onMounted, ref, computed } from 'vue'
import AdminLayout from '../components/AdminLayout.vue'

interface Book {
  id: number
  title: string
  author: string
  category: string
  year: number
  total_copies: number
  available_copies: number
}

interface Member {
  id: number
  name: string
  email: string
  joined_at: string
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

const searchQuery = ref('')
const statusFilter = ref<'Semua' | 'Dipinjam' | 'Dikembalikan'>('Semua')

const loading = ref(false)
const error = ref<string | null>(null)

// Form peminjaman baru
const showAddForm = ref(false)
const selectedMemberId = ref<number | null>(null)
const selectedBookId = ref<number | null>(null)
const dueDate = ref('') // "YYYY-MM-DD"
const saving = ref(false)

// tanggal minimal (hari ini) untuk input date
const today = computed(() => {
  const d = new Date()
  const yyyy = d.getFullYear()
  const mm = String(d.getMonth() + 1).padStart(2, '0')
  const dd = String(d.getDate()).padStart(2, '0')
  return `${yyyy}-${mm}-${dd}` // "YYYY-MM-DD"
})

// ---------------- Helper ----------------

const availableBooks = computed(() =>
  books.value.filter((b) => b.available_copies > 0),
)

const enrichedLoans = computed(() => {
  const now = new Date()

  return loans.value.map((loan) => {
    const book = books.value.find((b) => b.id === loan.book_id)
    const member = members.value.find((m) => m.id === loan.member_id)

    const due = new Date(loan.due_at)
    const returned = loan.returned_at ? new Date(loan.returned_at) : null

    const isReturned = !!returned
    const isLate = !isReturned && now > due

    const status = isReturned ? 'Dikembalikan' : 'Dipinjam'

    return {
      ...loan,
      bookTitle: book ? book.title : `#${loan.book_id}`,
      memberName: member ? member.name : `#${loan.member_id}`,
      status,
      isLate,
    }
  })
})

const visibleLoans = computed(() => {
  const q = searchQuery.value.toLowerCase().trim()
  const s = statusFilter.value

  return enrichedLoans.value.filter((l) => {
    const matchesText =
      !q ||
      l.bookTitle.toLowerCase().includes(q) ||
      l.memberName.toLowerCase().includes(q)

    const matchesStatus =
      s === 'Semua' ||
      (s === 'Dipinjam' && l.status === 'Dipinjam') ||
      (s === 'Dikembalikan' && l.status === 'Dikembalikan')

    return matchesText && matchesStatus
  })
})

function formatDate(dt: string): string {
  if (!dt) return '-'
  const d = new Date(dt)
  if (isNaN(d.getTime())) return dt
  return d.toLocaleString()
}

// ---------------- Load data ----------------

async function loadAll() {
  loading.value = true
  error.value = null
  try {
    const [booksRes, membersRes, loansRes] = await Promise.all([
      fetch('http://127.0.0.1:8000/books'),
      fetch('http://127.0.0.1:8000/members'),
      fetch('http://127.0.0.1:8000/loans'),
    ])

    if (!booksRes.ok) throw new Error('Gagal memuat books')
    if (!membersRes.ok) throw new Error('Gagal memuat members')
    if (!loansRes.ok) throw new Error('Gagal memuat loans')

    books.value = await booksRes.json()
    members.value = await membersRes.json()
    loans.value = await loansRes.json()
  } catch (e: any) {
    error.value = e.message ?? 'Gagal memuat data peminjaman'
  } finally {
    loading.value = false
  }
}

// ---------------- Actions ----------------

async function createLoan() {
  if (!selectedMemberId.value || !selectedBookId.value || !dueDate.value) {
    error.value = 'Pilih anggota, buku, dan tanggal jatuh tempo'
    return
  }

  saving.value = true
  error.value = null

  try {
    const res = await fetch('http://127.0.0.1:8000/loans', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        member_id: selectedMemberId.value,
        book_id: selectedBookId.value,
        due_date: dueDate.value, // format "YYYY-MM-DD"
      }),
    })
    if (!res.ok) throw new Error(`HTTP ${res.status}`)

    const created: Loan = await res.json()

    // backend pakai id = -1 untuk menandai gagal (stok habis / tanggal tidak valid)
    if (created.id < 0) {
      error.value =
        'Peminjaman gagal: stok buku habis atau tanggal jatuh tempo tidak valid'
      return
    }

    // Berhasil → reload semua data supaya stok & loans sinkron
    await loadAll()

    // reset form
    selectedMemberId.value = null
    selectedBookId.value = null
    dueDate.value = ''
    showAddForm.value = false
  } catch (e: any) {
    error.value = e.message ?? 'Gagal membuat peminjaman'
  } finally {
    saving.value = false
  }
}

async function returnLoan(id: number) {
  const ok = confirm(`Tandai peminjaman #${id} sebagai dikembalikan?`)
  if (!ok) return

  try {
    const res = await fetch(`http://127.0.0.1:8000/loans/${id}/return`, {
      method: 'POST',
    })
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const success: boolean = await res.json()
    if (!success) {
      alert('Gagal mengembalikan buku')
      return
    }

    // reload semua data dari backend
    await loadAll()
  } catch (e: any) {
    error.value = e.message ?? 'Gagal mengembalikan buku'
  }
}

onMounted(() => {
  loadAll()
})
</script>

<template>
  <AdminLayout title="Loans">
    <div class="min-h-full bg-gray-50 px-8 py-6 space-y-6">
      <!-- Header -->
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-xl font-semibold text-gray-900">Peminjaman</h2>
          <p class="text-sm text-gray-500">
            Kelola transaksi peminjaman dan pengembalian
          </p>
        </div>
        <button
          class="px-4 py-2 text-sm font-medium rounded-full bg-indigo-600 text-white hover:bg-indigo-700 shadow-sm"
          @click="showAddForm = true"
        >
          + Peminjaman Baru
        </button>
      </div>

      <p v-if="error" class="text-sm text-red-600">{{ error }}</p>

      <!-- Filter bar -->
      <section
        class="bg-white rounded-2xl border border-gray-200 shadow-sm px-6 py-4 space-y-3"
      >
        <div class="flex flex-wrap items-end gap-4">
          <div class="flex-1 min-w-[220px] space-y-1">
            <label class="text-xs font-medium text-gray-700">Pencarian</label>
            <input
              v-model="searchQuery"
              type="text"
              class="w-full border border-gray-200 rounded-lg px-3 py-2 text-xs bg-gray-50 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500"
              placeholder="Cari buku atau anggota"
            />
          </div>

          <div class="w-40 space-y-1">
            <label class="text-xs font-medium text-gray-700">Status</label>
            <select
              v-model="statusFilter"
              class="w-full border border-gray-200 rounded-lg px-3 py-2 text-xs bg-gray-50 focus:bg-white focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:border-indigo-500"
            >
              <option value="Semua">Semua</option>
              <option value="Dipinjam">Dipinjam</option>
              <option value="Dikembalikan">Dikembalikan</option>
            </select>
          </div>

          <button
            class="px-4 py-2 text-xs font-medium rounded-lg bg-indigo-600 text-white hover:bg-indigo-700 shadow-sm"
          >
            Filter
          </button>
        </div>
      </section>

      <!-- Tabel loans -->
      <section
        class="bg-white rounded-2xl border border-gray-200 shadow-sm overflow-hidden"
      >
        <div
          class="px-6 py-3 border-b border-gray-200 flex justify-between items-center"
        >
          <span class="text-sm font-semibold text-gray-900">
            Daftar Peminjaman
          </span>
          <span class="text-xs text-gray-500">
            {{ visibleLoans.length }} peminjaman
          </span>
        </div>

        <table class="w-full text-xs text-left">
          <thead class="bg-gray-50 text-gray-600">
            <tr>
              <th class="px-4 py-2 font-medium">ID</th>
              <th class="px-4 py-2 font-medium">Buku</th>
              <th class="px-4 py-2 font-medium">Anggota</th>
              <th class="px-4 py-2 font-medium">Tanggal Pinjam</th>
              <th class="px-4 py-2 font-medium">Jatuh Tempo</th>
              <th class="px-4 py-2 font-medium">Status</th>
              <th class="px-4 py-2 font-medium text-right">Aksi</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-gray-100">
            <tr
              v-for="loan in visibleLoans"
              :key="loan.id"
              class="hover:bg-gray-50"
            >
              <td class="px-4 py-2 text-gray-500">{{ loan.id }}</td>
              <td class="px-4 py-2 font-medium text-gray-900">
                {{ loan.bookTitle }}
              </td>
              <td class="px-4 py-2 text-gray-700">
                {{ loan.memberName }}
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
                  :class="
                    loan.status === 'Dikembalikan'
                      ? 'bg-emerald-50 text-emerald-700'
                      : loan.isLate
                      ? 'bg-red-50 text-red-700'
                      : 'bg-amber-50 text-amber-700'
                  "
                >
                  {{ loan.status }}
                </span>
              </td>
              <td class="px-4 py-2 text-right">
                <button
                  v-if="!loan.returned_at"
                  class="inline-flex px-3 py-1.5 text-[11px] rounded-full bg-emerald-600 text-white hover:bg-emerald-700"
                  @click="returnLoan(loan.id)"
                >
                  Tandai sudah dikembalikan
                </button>
                <span
                  v-else
                  class="text-[11px] text-gray-400"
                >
                  Selesai
                </span>
              </td>
            </tr>

            <tr v-if="!loading && visibleLoans.length === 0">
              <td
                colspan="7"
                class="px-4 py-4 text-center text-gray-500 text-xs"
              >
                Belum ada peminjaman.
              </td>
            </tr>
          </tbody>
        </table>
      </section>

      <!-- Modal peminjaman baru (pakai punyamu, cuma styling sudah oke) -->
      <!-- (biarkan script & markup modal yang kamu punya, atau kalau mau kita poles lagi nanti) -->
      <div
        v-if="showAddForm"
        class="fixed inset-0 bg-black/40 flex items-center justify-center z-50"
      >
        <div
          class="bg-white rounded-2xl shadow-xl w-full max-w-md p-6 space-y-4 text-xs"
        >
          <h3 class="text-sm font-semibold text-gray-900">
            Peminjaman Baru
          </h3>

          <div class="space-y-3">
            <div>
              <label class="block mb-1 text-gray-700">Anggota</label>
              <select
                v-model.number="selectedMemberId"
                class="w-full border border-gray-200 rounded-lg px-3 py-2"
              >
                <option :value="null" disabled>Pilih anggota...</option>
                <option
                  v-for="m in members"
                  :key="m.id"
                  :value="m.id"
                >
                  {{ m.name }} ({{ m.email }})
                </option>
              </select>
            </div>

            <div>
              <label class="block mb-1 text-gray-700">Buku</label>
              <select
                v-model.number="selectedBookId"
                class="w-full border border-gray-200 rounded-lg px-3 py-2"
              >
                <option :value="null" disabled>Pilih buku (tersedia)...</option>
                <option
                  v-for="b in availableBooks"
                  :key="b.id"
                  :value="b.id"
                >
                  {{ b.title }} – {{ b.author }} (sisa {{ b.available_copies }})
                </option>
              </select>
            </div>

            <div>
              <label class="block mb-1 text-gray-700">
                Tanggal Jatuh Tempo
              </label>
              <input
                v-model="dueDate"
                type="date"
                :min="today"
                class="w-full border border-gray-200 rounded-lg px-3 py-2"
              />
            </div>
          </div>

          <div class="flex justify-end gap-2 mt-2">
            <button
              class="px-3 py-1.5 rounded-full border border-gray-300 text-gray-700"
              @click="showAddForm = false"
              :disabled="saving"
            >
              Batal
            </button>
            <button
              class="px-4 py-1.5 rounded-full bg-indigo-600 text-white hover:bg-indigo-700 disabled:opacity-50"
              @click="createLoan"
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
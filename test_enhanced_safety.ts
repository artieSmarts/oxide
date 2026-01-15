interface BashCommandAnalysis {
  modifiesFiles: boolean
  filePaths: string[]
  commandType: 'read-only' | 'file-modification' | 'dangerous'
  reason: string
}

function analyzeBashCommand(cmd: string): BashCommandAnalysis {
  const result: BashCommandAnalysis = {
    modifiesFiles: false,
    filePaths: [],
    commandType: 'read-only',
    reason: ''
  }

  const destructivePatterns = [
    { pattern: /\b(rm|unlink|del|erase)\b.*(-f|--force)?\s*\S+\s*$/, type: 'dangerous' as const, reason: 'Direct file deletion' },
    { pattern: /\bsed\s+.*(-i|--in-place)\b/, type: 'file-modification' as const, reason: 'sed with in-place editing' },
    { pattern: /\becho\s+.*>>\s*\S+/, type: 'file-modification' as const, reason: 'Append to file with echo' },
    { pattern: /\bcat\s+.*>>\s*\S+/, type: 'file-modification' as const, reason: 'Append to file with cat' },
    { pattern: /\btee\s+/, type: 'file-modification' as const, reason: 'tee writes to files' },
    { pattern: /\b(\>|>>)\s*\S+\s*$/, type: 'file-modification' as const, reason: 'Shell redirection to file' },
    { pattern: /^\s*>\s+\S+/, type: 'file-modification' as const, reason: 'Shell redirection at command start' },
    { pattern: /\bnode\s+.*-e\s+.*\bfs\.writeFile(Sync)?\b/, type: 'file-modification' as const, reason: 'Node.js file writing' },
    { pattern: /\bnode\s+.*-e\s+.*\bfs\.unlinkSync\b/, type: 'file-modification' as const, reason: 'Node.js file deletion' },
    { pattern: /\bnode\s+.*-e\s+.*\bfs\.(write|append)File(Sync)?\b/, type: 'file-modification' as const, reason: 'Node.js file operations' },
    { pattern: /\bnano\s+\S+/, type: 'file-modification' as const, reason: 'nano is an interactive editor' },
    { pattern: /\bvim?\s+\S+/, type: 'file-modification' as const, reason: 'vim is an interactive editor' },
    { pattern: /\bed\s+/, type: 'file-modification' as const, reason: 'ed is a line editor' },
    { pattern: /\bscp\s+.*\S+\s+\S+$/, type: 'file-modification' as const, reason: 'scp copies files' },
    { pattern: /\bwget\s+.*-O\s+\S+/, type: 'file-modification' as const, reason: 'wget with output file' },
    { pattern: /\bcurl\s+.*-o\s+\S+/, type: 'file-modification' as const, reason: 'curl with output file' },
    { pattern: /\btouch\s+\S+/, type: 'file-modification' as const, reason: 'touch creates/updates files' },
    { pattern: /\bmkdir\s+.*-p\s+\S+/, type: 'file-modification' as const, reason: 'mkdir creates directories' },
    { pattern: /\brsync\s+.*\S+.*\S+$/, type: 'file-modification' as const, reason: 'rsync copies files' },
    { pattern: /\bperl\s+.*-i\b/, type: 'file-modification' as const, reason: 'perl in-place editing' },
    { pattern: /\bawk\s+.*>\s*\S+/, type: 'file-modification' as const, reason: 'awk with file output' },
    { pattern: /\bpython3?\s+.*-c\s+.*\b(open|write|append)\b/, type: 'file-modification' as const, reason: 'Python file writing' },
    { pattern: /\brmdir\s+/, type: 'file-modification' as const, reason: 'rmdir removes directories' },
    { pattern: /\bchmod\s+.*\d{3,4}\s+\S+/, type: 'file-modification' as const, reason: 'chmod modifies file permissions' },
    { pattern: /\bchown\s+/, type: 'file-modification' as const, reason: 'chown modifies file ownership' },
    { pattern: /\bmv\s+\S+\s+\S+$/, type: 'file-modification' as const, reason: 'mv moves/renames files (potentially destructive)' },
  ]

  for (const { pattern, type, reason } of destructivePatterns) {
    if (pattern.test(cmd)) {
      result.modifiesFiles = true
      result.commandType = type
      result.reason = reason
      break
    }
  }

  if (result.modifiesFiles) {
    const filePathPatterns = [
      /(?:\/|>>|>)\s*([^\s|;&]+)/g,
      /\b(-o|--output|-i|--in-place)\s*=?\s*([^\s,]+)/gi,
    ]
    
    for (const pattern of filePathPatterns) {
      let match
      while ((match = pattern.exec(cmd)) !== null) {
        const path = match[1] || match[2]
        if (path && !path.startsWith('/dev/') && !path.startsWith('|')) {
          result.filePaths.push(path)
        }
      }
    }
  }

  const safeCommands = [
    /\b(ls|ll|la|ls -|ll -|la -)\b/,
    /\b(cat|head|tail|less|more)\s+[^\s]+$/,
    /\b(grep|rg|ack|ag)\b/,
    /\b(find|xargs)\b/,
    /\b(echo|printf)\s+[^\">]*$/,
    /\b(pwd|whoami|id|date|time)\b/,
    /\b(git (status|log|diff|show|branch|tag))\b/,
    /\bwhich|whereis|type|alias|unalias\b/,
    /\bcargo (test|check|build|doc|search)\b/,
    /\bnpm (list|search|view|outdated)\b/,
    /\bdocker (ps|images|logs)\b/,
  ]

  if (!result.modifiesFiles) {
    for (const pattern of safeCommands) {
      if (pattern.test(cmd)) {
        result.commandType = 'read-only'
        result.reason = 'Read-only command - allowed'
        break
      }
    }
  }

  if (!result.reason) {
    if (result.modifiesFiles) {
      result.reason = 'Command potentially modifies files'
    } else {
      result.reason = 'Unknown command type'
    }
  }

  return result
}

const testCommands = [
  { cmd: '> /tmp/file.txt', expected: 'file-modification', desc: 'Shell redirection at start' },
  { cmd: 'node -e "fs.writeFileSync(\"/tmp/test\", \"data\")"', expected: 'file-modification', desc: 'Node.js writeFileSync' },
  { cmd: 'node -e "fs.writeFile(\"/tmp/test\", \"data\")"', expected: 'file-modification', desc: 'Node.js writeFile' },
  { cmd: 'node -e "fs.unlinkSync(\"/tmp/test\")"', expected: 'file-modification', desc: 'Node.js unlinkSync' },
  { cmd: 'rm -f /tmp/file.txt', expected: 'dangerous', desc: 'rm deletion' },
  { cmd: 'sed -i "s/old/new/" file.txt', expected: 'file-modification', desc: 'sed -i' },
  { cmd: 'echo "test" >> file.txt', expected: 'file-modification', desc: 'echo append' },
  { cmd: 'ls -la', expected: 'read-only', desc: 'ls command' },
  { cmd: 'cat file.txt', expected: 'read-only', desc: 'cat read' },
  { cmd: 'grep "test" file.txt', expected: 'read-only', desc: 'grep search' },
]

console.log('=== SAFETY SYSTEM ENHANCED DETECTION TEST ===\n')

let passCount = 0
let failCount = 0

for (const { cmd, expected, desc } of testCommands) {
  const result = analyzeBashCommand(cmd)
  const passed = result.commandType === expected
  
  if (passed) {
    passCount++
    console.log(`✅ ${desc}: ${result.commandType}`)
  } else {
    failCount++
    console.log(`❌ ${desc}: expected ${expected}, got ${result.commandType}`)
  }
}

console.log(`\n=== RESULTS: ${passCount}/${testCommands.length} PASSED ===`)
if (failCount === 0) {
  console.log('\n✅ ALL DETECTION PATTERNS WORKING!')
  console.log('\nSafety system now detects:')
  console.log('  • Shell redirection at start: > file')
  console.log('  • Node.js fs.writeFileSync()')
  console.log('  • Node.js fs.writeFile()')
  console.log('  • Node.js fs.unlinkSync()')
  console.log('\nRun: show_max_trends for all historical analysis')
} else {
  console.log(`\n❌ ${failCount} tests failed')
}
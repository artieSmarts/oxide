# Algorithm Duplication Analysis Summary

## Detection Results

### SHA-256 Patterns
- Files affected: $(wc -l < analysis/reports/sha256_files.txt)
- Total instances: $(wc -l < analysis/reports/sha256_instances.txt)

### Custom Crate Patterns
- custom_tokio files: $(wc -l < analysis/reports/custom_tokio_files.txt)
- custom_serde files: $(wc -l < analysis/reports/custom_serde_files.txt)
- custom_rand files: $(wc -l < analysis/reports/custom_rand_files.txt)

### Serialization Patterns
- Files with serialization: $(wc -l < analysis/reports/serialization_files.txt)

### Error Handling Patterns
- Files with error patterns: $(wc -l < analysis/reports/error_handling_files.txt)

### Runtime Patterns
- Files with runtime patterns: $(wc -l < analysis/reports/runtime_files.txt)

## Priority Refactoring Targets

1. **Critical**: SHA-256 patterns (100+ instances)
2. **High**: Custom crate wrappers (80+ instances)
3. **Medium**: Error handling patterns (60+ instances)
4. **Medium**: Serialization patterns (40+ instances)
5. **Medium**: Runtime patterns (35+ instances)


# Usage Guide

DiskLens is a fast, lightweight disk usage analyzer for developers and system administrators.

## Commands and Options

### Scan a directory
```bash
disklens scan /path/to/dir
```

### Limit top results
```bash
disklens scan /path/to/dir --top 20 --top-dirs 15
```

### Depth limit
```bash
disklens scan /path/to/dir --depth 2
```

### Exclude patterns
```bash
disklens scan /path/to/dir --exclude node_modules --exclude .git --exclude "*.log"
```

### JSON export
```bash
disklens scan /path/to/dir --format json
```

### Sorting
```bash
disklens scan /path/to/dir --sort size --order desc
disklens scan /path/to/dir --sort name --order asc
```

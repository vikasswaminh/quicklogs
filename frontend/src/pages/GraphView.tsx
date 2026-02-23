import { useEffect, useState, useCallback } from 'react'
import {
  ReactFlow,
  Node,
  Edge,
  Controls,
  Background,
  useNodesState,
  useEdgesState,
  NodeTypes,
} from '@xyflow/react'
import '@xyflow/react/dist/style.css'
import { Search, ZoomIn, ZoomOut, Maximize } from 'lucide-react'
import { listNodes, listEdges, getBlastRadius } from '../api/client'
import type { GraphNode, GraphEdge } from '../types'
import toast from 'react-hot-toast'

const nodeColors: Record<string, string> = {
  identity: '#3b82f6',
  resource: '#10b981',
  service: '#f59e0b',
  network: '#8b5cf6',
  device: '#ec4899',
}

const CustomNode = ({ data }: { data: any }) => {
  return (
    <div
      className="px-4 py-2 rounded-lg shadow-md border-2 bg-white"
      style={{ borderColor: nodeColors[data.node_type] || '#6b7280' }}
    >
      <div className="flex items-center gap-2">
        <div
          className="w-3 h-3 rounded-full"
          style={{ backgroundColor: nodeColors[data.node_type] || '#6b7280' }}
        />
        <span className="text-sm font-medium text-gray-900">{data.label}</span>
      </div>
      {data.risk_score > 50 && (
        <div className="mt-1 text-xs text-red-600 font-medium">
          Risk: {data.risk_score.toFixed(1)}
        </div>
      )}
    </div>
  )
}

const nodeTypes: NodeTypes = {
  custom: CustomNode,
}

export default function GraphView() {
  const [nodes, setNodes, onNodesChange] = useNodesState([])
  const [edges, setEdges, onEdgesChange] = useEdgesState([])
  const [isLoading, setIsLoading] = useState(true)
  const [selectedNode, setSelectedNode] = useState<string | null>(null)
  const [searchQuery, setSearchQuery] = useState('')

  const transformToReactFlow = useCallback(
    (graphNodes: GraphNode[], graphEdges: GraphEdge[]) => {
      const flowNodes: Node[] = graphNodes.map((node, index) => ({
        id: node.id,
        type: 'custom',
        position: {
          x: (index % 10) * 200 + Math.random() * 50,
          y: Math.floor(index / 10) * 150 + Math.random() * 50,
        },
        data: {
          label: node.label,
          node_type: node.node_type,
          risk_score: node.risk_score,
        },
      }))

      const flowEdges: Edge[] = graphEdges.map((edge) => ({
        id: edge.id,
        source: edge.source.id,
        target: edge.target.id,
        label: edge.relationship,
        animated: true,
        style: { stroke: '#6b7280' },
      }))

      return { nodes: flowNodes, edges: flowEdges }
    },
    []
  )

  const fetchGraphData = useCallback(async () => {
    setIsLoading(true)
    try {
      const [nodesRes, edgesRes] = await Promise.all([
        listNodes(100),
        listEdges(200),
      ])

      if (nodesRes.data.success && edgesRes.data.success) {
        const { nodes: flowNodes, edges: flowEdges } = transformToReactFlow(
          nodesRes.data.data,
          edgesRes.data.data
        )
        setNodes(flowNodes)
        setEdges(flowEdges)
      }
    } catch (error) {
      toast.error('Failed to fetch graph data')
    } finally {
      setIsLoading(false)
    }
  }, [setNodes, setEdges, transformToReactFlow])

  useEffect(() => {
    fetchGraphData()
  }, [fetchGraphData])

  const handleNodeClick = async (_: React.MouseEvent, node: Node) => {
    setSelectedNode(node.id)
    try {
      const response = await getBlastRadius(node.id, 2)
      if (response.data.success) {
        const blastRadius = response.data.data
        toast.success(
          `Blast radius: ${blastRadius.total_affected} nodes affected`
        )
      }
    } catch (error) {
      console.error('Failed to get blast radius:', error)
    }
  }

  const handleSearch = async () => {
    if (!searchQuery.trim()) return
    // Filter nodes based on search
    const filteredNodes = nodes.filter(
      (n) =>
        n.data.label.toLowerCase().includes(searchQuery.toLowerCase()) ||
        n.data.node_type.toLowerCase().includes(searchQuery.toLowerCase())
    )
    if (filteredNodes.length > 0) {
      // Center view on first match
      toast.success(`Found ${filteredNodes.length} matching nodes`)
    } else {
      toast.error('No nodes found')
    }
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Graph View</h1>
          <p className="text-gray-600 mt-1">
            Visualize identity-resource relationships and attack paths
          </p>
        </div>
        <div className="flex items-center gap-2">
          <div className="relative">
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && handleSearch()}
              placeholder="Search nodes..."
              className="input pl-10 w-64"
            />
            <Search
              className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-400 cursor-pointer"
              onClick={handleSearch}
            />
          </div>
        </div>
      </div>

      {/* Legend */}
      <div className="card py-3">
        <div className="flex flex-wrap gap-4">
          {Object.entries(nodeColors).map(([type, color]) => (
            <div key={type} className="flex items-center gap-2">
              <div
                className="w-3 h-3 rounded-full"
                style={{ backgroundColor: color }}
              />
              <span className="text-sm text-gray-700 capitalize">{type}</span>
            </div>
          ))}
        </div>
      </div>

      {/* Graph Canvas */}
      <div className="card h-[600px] p-0 overflow-hidden">
        {isLoading ? (
          <div className="flex items-center justify-center h-full">
            <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-primary-600" />
          </div>
        ) : (
          <ReactFlow
            nodes={nodes}
            edges={edges}
            onNodesChange={onNodesChange}
            onEdgesChange={onEdgesChange}
            onNodeClick={handleNodeClick}
            nodeTypes={nodeTypes}
            fitView
          >
            <Background />
            <Controls />
          </ReactFlow>
        )}
      </div>

      {/* Selected Node Info */}
      {selectedNode && (
        <div className="card">
          <h3 className="text-lg font-semibold text-gray-900 mb-2">
            Selected Node
          </h3>
          <p className="text-sm text-gray-600">
            ID: <span className="font-mono">{selectedNode}</span>
          </p>
          <p className="text-sm text-gray-500 mt-1">
            Click on any node to see its blast radius analysis
          </p>
        </div>
      )}
    </div>
  )
}

<script setup>
import { ref, reactive, computed, watch } from "vue";
import { ElMessage, ElNotification } from "element-plus";
import { CirclePlusFilled, VideoPause, CircleCloseFilled, RefreshRight, WarningFilled } from "@element-plus/icons-vue";
import { invoke } from '@tauri-apps/api/core';

// 发送模式：时间模式或条数模式
const sendMode = ref('count'); // 'time' 或 'count'

// 模板标签页
const activeTemplateTab = ref('list');

// 倒计时相关
const countdown = ref(0);
const isCountingDown = ref(false);

// 表单数据
const form = reactive({
  // 消息内容
  message: '',
  
  // 发送配置
  sendConfig: {
    // 时间模式：发送时长（秒）
    duration: 10,
    // 条数模式：发送条数
    count: 5,
    // 发送间隔（毫秒）
    interval: 1000,
    // 倒计时秒数
    countdownSeconds: 3 // 默认3秒
  },
  
  // 安全限制
  limits: {
    // 最长发送时间（秒）
    maxDuration: 600, // 默认5分钟
    // 最多发送条数
    maxCount: 1000, // 默认100条
    // 最小间隔（毫秒）
    minInterval: 100, // 默认500ms
    // 最大间隔（毫秒）
    maxInterval: 10000, // 默认10秒
    // 最小倒计时秒数
    minCountdownSeconds: 1, // 最少1秒
    // 最大倒计时秒数
    maxCountdownSeconds: 10 // 最多10秒
  },
  
  // 发送状态
  status: {
    isSending: false,
    currentCount: 0,
    elapsedTime: 0,
    progress: 0
  }
});

// 模板相关
const templates = ref([]);
const showTemplateDialog = ref(false);
const templateForm = reactive({ id: null, name: '', content: '' });
const templateDialogTitle = ref('添加模板');

// 初始化加载模板
const loadTemplates = () => {
  const savedTemplates = localStorage.getItem('messageTemplates');
  if (savedTemplates) {
    templates.value = JSON.parse(savedTemplates);
  }
};

// 保存模板到本地存储
const saveTemplatesToStorage = () => {
  localStorage.setItem('messageTemplates', JSON.stringify(templates.value));
};

// 初始化加载模板
loadTemplates();

// 设置弹窗状态
const showSettingsDialog = ref(false);
// 设置表单（用于弹窗编辑）
const settingsForm = reactive({
  maxDuration: form.limits.maxDuration,
  maxCount: form.limits.maxCount,
  minInterval: form.limits.minInterval,
  maxInterval: form.limits.maxInterval
});

// 保存设置
const saveSettings = () => {
  // 验证设置的合理性
  if (settingsForm.minInterval > settingsForm.maxInterval) {
    ElMessage.error('最小间隔不能大于最大间隔');
    return;
  }
  
  // 更新实际限制
  form.limits.maxDuration = settingsForm.maxDuration;
  form.limits.maxCount = settingsForm.maxCount;
  form.limits.minInterval = settingsForm.minInterval;
  form.limits.maxInterval = settingsForm.maxInterval;
  
  // 关闭弹窗
  showSettingsDialog.value = false;
  ElMessage.success('安全限制设置已更新');
};

// 重置设置到默认值
const resetSettings = () => {
  settingsForm.maxDuration = 600; // 默认5分钟
  settingsForm.maxCount = 1000; // 默认1000条
  settingsForm.minInterval = 100; // 默认100ms
  settingsForm.maxInterval = 10000; // 默认10秒
};

// 计算属性：发送进度百分比
const progressPercent = computed(() => {
  if (sendMode.value === 'time') {
    return Math.min((form.status.elapsedTime / form.sendConfig.duration) * 100, 100);
  } else {
    return Math.min((form.status.currentCount / form.sendConfig.count) * 100, 100);
  }
});

// 验证表单
const validateForm = () => {
  if (!form.message.trim()) {
    ElMessage.error('请输入发送消息内容');
    return false;
  }
  
  if (sendMode.value === 'time') {
    if (form.sendConfig.duration <= 0) {
      ElMessage.error('发送时长必须大于0');
      return false;
    }
    if (form.sendConfig.duration > form.limits.maxDuration) {
      ElMessage.error(`发送时长不能超过${form.limits.maxDuration}秒`);
      return false;
    }
  } else {
    if (form.sendConfig.count <= 0) {
      ElMessage.error('发送条数必须大于0');
      return false;
    }
    if (form.sendConfig.count > form.limits.maxCount) {
      ElMessage.error(`发送条数不能超过${form.limits.maxCount}条`);
      return false;
    }
  }
  
  if (form.sendConfig.interval < form.limits.minInterval) {
    ElMessage.error(`发送间隔不能小于${form.limits.minInterval}毫秒`);
    return false;
  }
  
  if (form.sendConfig.interval > form.limits.maxInterval) {
    ElMessage.error(`发送间隔不能超过${form.limits.maxInterval}毫秒`);
    return false;
  }
  
  return true;
};

// 发送定时器
let sendTimer = null;
let progressTimer = null;
let startTime = null;

watch(() => form.status.isSending, (newValue) => {
  console.log('form.status.isSending', form.status.isSending, newValue);
  console.log(isCountingDown.value);
  
});

// 开始发送
const startSending = async () => {
  if (!validateForm()) return;
  
  // 重置状态
  form.status.isSending = true;
  form.status.currentCount = 0;
  form.status.elapsedTime = 0;
  form.status.progress = 0;
  
  // 设置倒计时为表单中配置的秒数
  countdown.value = form.sendConfig.countdownSeconds;
  isCountingDown.value = true;
  
  // 创建倒计时定时器
  const countdownTimer = setInterval(() => {
    countdown.value--;
    
    if (countdown.value <= 0) {
      clearInterval(countdownTimer);
      isCountingDown.value = false;
      
      // 倒计时结束，开始发送消息
      sendMessages();
    }
  }, 1000);
};

// 发送消息函数
const sendMessages = async () => {
  // 发送模式判断
  const message = form.message;
  const interval = form.sendConfig.interval;
  let count = 0;
  
  if (sendMode.value === 'count') {
    count = form.sendConfig.count;
  } else {
    // 根据时间模式计算发送次数
    const duration = form.sendConfig.duration * 1000; // 转换为毫秒
    count = Math.max(1, Math.floor(duration / interval));
  }
  
  // 更新状态
  form.status.isSending = true;
  form.status.currentCount = 0;
  form.status.elapsedTime = 0;
  
  // 设置进度更新定时器，轮询后端获取实际进度
  const progressTimer = setInterval(async () => {
    try {
      const progress = await invoke('get_send_progress');

      console.log("当前发送", progress);
      
      
      // 更新前端状态
      form.status.currentCount = progress.currentCount;
      form.status.elapsedTime = progress.elapsedTime;
      
      // 如果发送已完成，清除定时器
      if (!progress.isSending && form.status.isSending) {
        console.log(444);
        
        clearInterval(progressTimer);
        form.status.isSending = false;
        
        // 显示完成通知
        ElNotification.success(`已完成发送：共发送${form.status.currentCount}条消息`);
      }
    } catch (error) {
      console.error('获取发送进度失败:', error);
    }
  }, 100);
  
  // 调用后端发送命令
  try {
    // 调用后端的send_keys命令
    if (sendMode.value === 'count') {
      // 条数模式：只传递count参数
      await invoke('send_keys', {
        message,
        interval,
        count,
        duration: null
      });
    } else {
      // 时间模式：传递duration参数
      const duration = form.sendConfig.duration * 1000; // 转换为毫秒
      await invoke('send_keys', {
        message,
        interval,
        count: Number.MAX_SAFE_INTEGER, // 时间模式下count设为最大值
        duration
      });
    }
  } catch (error) {
    console.error('发送消息失败:', error);
    ElMessage.error('发送消息失败，请重试');
    
    // 清除进度定时器
    clearInterval(progressTimer);
    form.status.isSending = false;
  }
};



// 暂停发送
// const pauseSending = () => {
//   if (!form.status.isSending) return;
  
//   form.status.isSending = false;
//   clearTimeout(sendTimer);
//   clearInterval(progressTimer);
  
//   ElMessage.info('已暂停发送');
// };

// 停止发送
const stopSending = async () => {
  console.log(333);
  
  // 停止倒计时
  isCountingDown.value = false;
  form.status.isSending = false;
  
  try {
    await invoke('stop_sending');
    ElMessage.success('已完全停止发送');
  } catch (error) {
    console.error('停止发送失败:', error);
    ElMessage.error('停止发送失败，请重试');
  }
};

// 重置表单
const resetForm = () => {
  stopSending();
  
  form.message = '';
  form.sendConfig = {
    duration: 10,
    count: 5,
    interval: 1000
  };
  form.status = {
    isSending: false,
    currentCount: 0,
    elapsedTime: 0,
    progress: 0
  };
  
  ElMessage.info('表单已重置');
};

// 保存为模板
const saveAsTemplate = () => {
  if (!form.message.trim()) {
    ElMessage.error('请先输入消息内容');
    return;
  }
  
  // 显示添加模板弹窗
  templateForm.id = null;
  templateForm.name = '';
  templateForm.content = form.message;
  templateDialogTitle.value = '添加模板';
  activeTemplateTab.value = 'form'; // 切换到添加编辑模板tab页
  showTemplateDialog.value = true;
};

// 打开模板管理
const showTemplateManager = () => {
  // 显示模板管理弹窗
  templateDialogTitle.value = '模板管理';
  showTemplateDialog.value = true;
};

// 添加/编辑模板
const saveTemplate = () => {
  if (!templateForm.name.trim()) {
    ElMessage.error('请输入模板名称');
    return;
  }
  
  if (!templateForm.content.trim()) {
    ElMessage.error('请输入模板内容');
    return;
  }
  
  if (templateForm.id) {
    // 编辑现有模板
    const index = templates.value.findIndex(t => t.id === templateForm.id);
    if (index !== -1) {
      templates.value[index] = { ...templateForm };
      ElMessage.success('模板已更新');
    }
  } else {
    // 添加新模板
    const newTemplate = {
      id: Date.now(),
      name: templateForm.name,
      content: templateForm.content,
      createdAt: new Date().toISOString()
    };
    templates.value.push(newTemplate);
    ElMessage.success('模板已添加');
  }
  
  // 保存到本地存储
  saveTemplatesToStorage();
  resetTemplateForm();
  showTemplateDialog.value = false;
};

// 重置模板表单
const resetTemplateForm = () => {
  templateForm.id = null;
  templateForm.name = '';
  templateForm.content = '';
  activeTemplateTab.value = 'list'; // 返回模板列表tab页
};

// 编辑模板
const editTemplate = (template) => {
  templateForm.id = template.id;
  templateForm.name = template.name;
  templateForm.content = template.content;
  templateDialogTitle.value = '编辑模板';
  activeTemplateTab.value = 'form'; // 切换到添加编辑模板tab页
  showTemplateDialog.value = true;
};

// 删除模板
const deleteTemplate = (id) => {
  if (confirm('确定要删除这个模板吗？')) {
    templates.value = templates.value.filter(t => t.id !== id);
    saveTemplatesToStorage();
    ElMessage.success('模板已删除');
  }
};

// 使用模板
const useTemplate = (template) => {
  form.message = template.content;
  showTemplateDialog.value = false;
  ElMessage.success('已加载模板内容');
};

// 用于控制复制反馈的显示频率
let lastCopyFeedbackTime = 0;
const COPY_FEEDBACK_INTERVAL = 2000; // 2秒内只显示一次反馈

// 监听消息内容变化，自动复制到剪贴板
watch(
  () => form.message,
  (newMessage) => {
    if (newMessage.trim()) {
      navigator.clipboard.writeText(newMessage)
        .then(() => {
          const now = Date.now();
          // 限制反馈频率，避免频繁提示
          if (now - lastCopyFeedbackTime > COPY_FEEDBACK_INTERVAL) {
            // ElMessage.success('消息内容已自动复制到剪贴板');
            lastCopyFeedbackTime = now;
          }
        })
        .catch(err => {
          console.error('复制到剪贴板失败:', err);
          ElMessage.error('复制到剪贴板失败，请手动复制');
        });
    }
  }
);
</script>

<template>
  <div class="message-sender-container">
    <!-- 粒子效果元素 -->
    <div class="particle"></div>
    <div class="particle"></div>
    <div class="particle"></div>
    
    <!-- 全屏倒计时显示 -->
    <div v-if="isCountingDown" class="countdown-overlay">
      <div class="countdown-content">
        <div class="countdown-title">请切换到目标窗口</div>
        <div class="countdown-number">{{ countdown }}</div>
        <div class="countdown-subtitle">秒后开始发送</div>
      </div>
    </div>
    
    <h1 class="app-title">🚀 连发消息工具</h1>
    
    <div class="main-content">
      <!-- 消息输入区域 -->
      <el-card class="message-input-card">
        <template #header>
          <div class="card-header">
            <span>消息内容</span>
            <div class="header-buttons">
              <el-button type="primary" size="small" @click="saveAsTemplate">
                保存模板
              </el-button>
              <el-button type="success" size="small" @click="showTemplateManager">
                模板管理
              </el-button>
            </div>
          </div>
        </template>
        <el-input
          v-model="form.message"
          type="textarea"
          :rows="5"
          placeholder="请输入要发送的消息..."
          :disabled="form.status.isSending"
        />
      </el-card>
      
      <!-- 发送配置区域 -->
      <el-card class="send-config-card">
        <template #header>
          <div class="card-header">
            <span>发送配置</span>
            <el-button 
              type="primary" 
              size="small" 
              @click="showSettingsDialog = true"
              :disabled="form.status.isSending"
            >
              <el-icon><CirclePlusFilled /></el-icon> 设置
            </el-button>
          </div>
        </template>
        
        <div class="config-content">
          <!-- 发送模式选择 -->
          <el-radio-group v-model="sendMode" :disabled="form.status.isSending">
            <el-radio-button label="time">时间模式</el-radio-button>
            <el-radio-button label="count">条数模式</el-radio-button>
          </el-radio-group>
          
          <!-- 发送参数配置 -->
          <div class="config-form">
            <!-- 时间模式配置 -->
            <el-form-item label="发送时长" v-if="sendMode === 'time'">
              <el-input-number
                v-model="form.sendConfig.duration"
                :min="1"
                :max="form.limits.maxDuration"
                :disabled="form.status.isSending"
              />
              <span class="unit">秒</span>
              <span class="limit-hint">（最大{{ form.limits.maxDuration }}秒）</span>
            </el-form-item>
            
            <!-- 条数模式配置 -->
            <el-form-item label="发送条数" v-else>
              <el-input-number
                v-model="form.sendConfig.count"
                :min="1"
                :max="form.limits.maxCount"
                :disabled="form.status.isSending"
              />
              <span class="unit">条</span>
              <span class="limit-hint">（最大{{ form.limits.maxCount }}条）</span>
            </el-form-item>
            
            <!-- 发送间隔配置 -->
            <el-form-item label="发送间隔">
              <el-slider
                v-model="form.sendConfig.interval"
                :min="form.limits.minInterval"
                :max="form.limits.maxInterval"
                :disabled="form.status.isSending"
                show-input
                :input-size="'small'"
              />
              <span class="unit">毫秒</span>
              <span class="limit-hint">（{{ form.limits.minInterval }}-{{ form.limits.maxInterval }}ms）</span>
            </el-form-item>
            
            <!-- 倒计时配置 -->
            <el-form-item label="倒计时秒数">
              <el-input-number
                v-model="form.sendConfig.countdownSeconds"
                :min="form.limits.minCountdownSeconds"
                :max="form.limits.maxCountdownSeconds"
                :disabled="form.status.isSending"
                :input-size="'small'"
              />
              <span class="unit">秒</span>
              <span class="limit-hint">（{{ form.limits.minCountdownSeconds }}-{{ form.limits.maxCountdownSeconds }}秒）</span>
            </el-form-item>
          </div>
        </div>
      </el-card>
      
      <!-- 全屏进度显示 -->
      <div class="fullscreen-progress" v-if="form.status.isSending">
        <div class="progress-content">
          <div class="progress-mode">{{ sendMode === 'count' ? '条数模式' : '时间模式' }}</div>
          <div class="progress-info">
            <span class="progress-value">
              {{ sendMode === 'count' ? 
                `${form.status.currentCount}/${form.sendConfig.count}` : 
                `${form.status.elapsedTime}秒/${form.sendConfig.duration}秒`
              }}
            </span>
            <span class="progress-label">
              {{ sendMode === 'count' ? '已发送/总条数' : '已用时/总时长' }}
            </span>
          </div>
          <el-progress 
            :percentage="progressPercent" 
            :status="progressPercent === 100 ? 'success' : 'active'"
            class="progress-bar"
          />
          <div class="elapsed-time">已发送：{{ form.status.currentCount }}条</div>
          <div class="progress-controls">
            <el-button 
              type="warning" 
              size="large"
              @click="stopSending"
              class="stop-button"
            >
              <el-icon><CircleCloseFilled /></el-icon>
              停止发送
            </el-button>
          </div>
        </div>
      </div>
      
      <!-- 发送控制区域 -->
      <el-card class="control-card">
        <template #header>
          <div class="card-header">
            <span>发送控制</span>
          </div>
        </template>
        
        <div class="control-content">
          <!-- 发送状态显示 -->
          <div class="status-info" v-if="form.status.isSending">
            <el-progress 
              :percentage="progressPercent" 
              :status="progressPercent === 100 ? 'success' : 'active'"
            />
            <div class="status-details">
              <span>发送进度：{{ form.status.currentCount }}条 / {{ sendMode === 'time' ? form.sendConfig.duration + '秒' : form.sendConfig.count + '条' }}</span>
              <span>已用时：{{ form.status.elapsedTime }}秒</span>
            </div>
          </div>
          
          <!-- 控制按钮 -->
          <div class="control-buttons">
            <el-button 
              type="primary" 
              size="large"
              @click="startSending"
              :disabled="form.status.isSending"
            >
              <el-icon><CirclePlusFilled /></el-icon>
              开始发送
            </el-button>
            
            <!-- <el-button 
              type="warning" 
              size="large"
              @click="pauseSending"
              :disabled="!form.status.isSending"
            >
              <el-icon><VideoPause /></el-icon>
              暂停发送
            </el-button> -->
            
            <el-button 
              type="warning" 
              size="large"
              @click="stopSending"
              :disabled="!form.status.isSending && !isCountingDown"
            >
              <el-icon><CircleCloseFilled /></el-icon>
              停止发送
            </el-button>
            
            <el-button 
              size="large"
              @click="resetForm"
            >
              <el-icon><RefreshRight /></el-icon>
              重置
            </el-button>
          </div>
        </div>
      </el-card>
      
      <!-- 设置弹窗 -->
      <el-dialog
        v-model="showSettingsDialog"
        title="安全限制设置"
        width="500px"
        center
      >
        <el-form label-width="auto">
          <el-form-item label="最长发送时间（秒）">
            <el-input-number
              v-model="settingsForm.maxDuration"
              :min="10"
              :max="3600"
              :step="10"
            />
            <span class="limit-hint">（10-3600秒）</span>
          </el-form-item>
          
          <el-form-item label="最多发送条数">
            <el-input-number
              v-model="settingsForm.maxCount"
              :min="10"
              :max="10000"
              :step="10"
            />
            <span class="limit-hint">（10-10000条）</span>
          </el-form-item>
          
          <el-form-item label="最小间隔（毫秒）">
            <el-input-number
              v-model="settingsForm.minInterval"
              :min="1"
              :max="5000"
              :step="50"
            />
            <span class="limit-hint">（1-5000毫秒）</span>
          </el-form-item>
          
          <el-form-item label="最大间隔（毫秒）">
            <el-input-number
              v-model="settingsForm.maxInterval"
              :min="1000"
              :max="30000"
              :step="100"
            />
            <span class="limit-hint">（1000-30000毫秒）</span>
          </el-form-item>
        </el-form>
        
        <template #footer>
          <div class="dialog-footer">
            <el-button @click="resetSettings">重置默认</el-button>
            <el-button type="primary" @click="saveSettings">保存设置</el-button>
          </div>
        </template>
      </el-dialog>

      <!-- 模板管理弹窗 -->
      <el-dialog
        v-model="showTemplateDialog"
        :title="templateDialogTitle"
        width="600px"
        center
      >
        <el-tabs v-model="activeTemplateTab">
          <!-- 模板列表 -->
          <el-tab-pane label="模板列表" name="list">
            <el-table :data="templates" stripe style="width: 100%">
              <el-table-column prop="name" label="模板名称" min-width="150" />
              <el-table-column prop="content" label="模板内容" min-width="300" show-overflow-tooltip />
              <el-table-column prop="createdAt" label="创建时间" min-width="180" :formatter="(row) => new Date(row.createdAt).toLocaleString()" />
              <el-table-column label="操作" width="200" fixed="right">
                <template #default="scope">
                  <el-button type="primary" size="small" @click="useTemplate(scope.row)">
                    使用
                  </el-button>
                  <el-button type="success" size="small" @click="editTemplate(scope.row)">
                    编辑
                  </el-button>
                  <el-button type="danger" size="small" @click="deleteTemplate(scope.row.id)">
                    删除
                  </el-button>
                </template>
              </el-table-column>
            </el-table>
            
            <div v-if="templates.length === 0" class="empty-templates">
              <el-empty description="暂无模板，请先添加" />
            </div>
          </el-tab-pane>
          
          <!-- 添加/编辑模板 -->
          <el-tab-pane label="添加/编辑模板" name="form">
            <el-form label-width="80px">
              <el-form-item label="模板名称">
                <el-input v-model="templateForm.name" placeholder="请输入模板名称" />
              </el-form-item>
              <el-form-item label="模板内容">
                <el-input
                  v-model="templateForm.content"
                  type="textarea"
                  :rows="6"
                  placeholder="请输入模板内容"
                />
              </el-form-item>
            </el-form>
          </el-tab-pane>
        </el-tabs>
        
        <template #footer>
          <div class="dialog-footer">
            <el-button @click="resetTemplateForm(); showTemplateDialog = false">关闭</el-button>
            <el-button type="primary" v-if="activeTemplateTab === 'form'" @click="saveTemplate">
              {{ templateForm.id ? '更新' : '保存' }}模板
            </el-button>
          </div>
        </template>
      </el-dialog>

      <!-- 安全提示 -->
      <el-card class="safety-tips-card">
        <template #header>
          <div class="card-header">
            <span><el-icon class="warning-icon"><WarningFilled /></el-icon> 安全提示</span>
          </div>
        </template>
        <div class="safety-tips">
          <el-alert
            title="使用须知"
            type="primary"
            :closable="false"
            show-icon
          >
            <ul>
              <li>请遵守相关平台的使用规则，合理使用本工具</li>
              <li>建议设置适当的发送间隔，避免对目标系统造成压力</li>
              <li>系统已预设安全限制，请勿尝试绕过</li>
              <li>发送敏感信息前请仔细确认</li>
            </ul>
          </el-alert>
        </div>
      </el-card>
    </div>
  </div>
</template>

<style scoped lang="scss">
// 动态背景动画
@keyframes animateBg {
  0% {
    background-position: 0% 50%;
  }
  50% {
    background-position: 100% 50%;
  }
  100% {
    background-position: 0% 50%;
  }
}

// 粒子动画效果
@keyframes float {
  0% {
    transform: translateY(0px) translateX(0px);
  }
  25% {
    transform: translateY(-10px) translateX(5px);
  }
  50% {
    transform: translateY(0px) translateX(10px);
  }
  75% {
    transform: translateY(10px) translateX(5px);
  }
  100% {
    transform: translateY(0px) translateX(0px);
  }
}

.message-sender-container {
  min-height: 100vh;
  padding: 20px;
  position: relative;
  overflow: hidden;
  
  // 暗色系动态渐变背景
  background: linear-gradient(-45deg, #1a1a2e, #16213e, #0f3460, #1a1a2e);
  background-size: 400% 400%;
  animation: animateBg 15s ease infinite;
  
  // 添加粒子效果
  &::before,
  &::after {
    content: '';
    position: absolute;
    width: 60px;
    height: 60px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.1);
    box-shadow: 0 0 20px rgba(102, 126, 234, 0.3);
    animation: float 20s ease-in-out infinite;
  }
  
  &::before {
    top: 10%;
    left: 10%;
    animation-delay: 0s;
  }
  
  &::after {
    bottom: 10%;
    right: 10%;
    animation-delay: 10s;
  }
  
  // 添加更多粒子
  & .particle {
    position: absolute;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.05);
    box-shadow: 0 0 10px rgba(102, 126, 234, 0.2);
    animation: float 15s ease-in-out infinite;
  }
  
  & .particle:nth-child(1) {
    top: 20%;
    right: 20%;
    animation-delay: 2s;
  }
  
  & .particle:nth-child(2) {
    bottom: 30%;
    left: 25%;
    animation-delay: 5s;
  }
  
  & .particle:nth-child(3) {
    top: 60%;
    right: 30%;
    animation-delay: 8s;
  }
  
  .app-title {
    text-align: center;
    color: white;
    font-size: 28px;
    font-weight: bold;
    margin-bottom: 30px;
    text-shadow: 0 2px 10px rgba(102, 126, 234, 0.5);
    position: relative;
    z-index: 1;
  }
  
  .main-content {
    max-width: 800px;
    margin: 0 auto;
    position: relative;
    z-index: 1;
    
    .el-card {
      margin-bottom: 20px;
      border-radius: 12px;
      box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
      backdrop-filter: blur(10px);
      background: rgba(255, 255, 255, 0.05);
      border: 1px solid rgba(255, 255, 255, 0.1);
      
      .card-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
        font-weight: bold;
        font-size: 16px;
        color: #ffffff;
      }

      .header-buttons {
        display: flex;
        gap: 8px;
      }

      .empty-templates {
        text-align: center;
        padding: 20px;
      }
      
      // 卡片内容区域样式调整
      .el-input,
      .el-input-number,
      .el-slider,
      .el-radio-button__inner,
      .el-form-item__label {
        color: #ffffff;
      }
      
      .el-textarea__inner,
      .el-input__inner,
      .el-input-number__decrease,
      .el-input-number__increase,
      .el-input-number__input {
        background: rgba(255, 255, 255, 0.1);
        border-color: rgba(255, 255, 255, 0.2);
        color: #ffffff;
      }
      
      .el-textarea__inner:focus,
      .el-input__inner:focus,
      .el-input-number__input:focus {
        background: rgba(255, 255, 255, 0.15);
        border-color: rgba(102, 126, 234, 0.5);
      }
      
      .el-slider__button {
        border-color: rgba(102, 126, 234, 0.8);
        background: rgba(102, 126, 234, 0.8);
      }
      
      .el-slider__bar {
        background: rgba(102, 126, 234, 0.8);
      }
      
      .el-slider__runway {
        background: rgba(255, 255, 255, 0.1);
      }
    }
    
    .message-input-card {
      .el-textarea {
        width: 100%;
      }
    }
    
    .send-config-card {
      .config-content {
        .el-radio-group {
          margin-bottom: 20px;
        }
        
        .config-form {
          .el-form-item {
            margin-bottom: 15px;

            :deep(.el-form-item__label) {
              color: rgba(255, 255, 255, 0.7);
            }
            
            .unit {
              margin: 0 10px;
              color: rgba(255, 255, 255, 0.7);
            }
            
            .limit-hint {
              color: rgba(255, 255, 255, 0.5);
              font-size: 12px;
            }
          }
        }
      }
    }
    
    .control-card {
      .control-content {
        .status-info {
          margin-bottom: 20px;
          
          .status-details {
            display: flex;
            justify-content: space-between;
            margin-top: 10px;
            font-size: 14px;
            color: rgba(255, 255, 255, 0.7);
          }
        }
        
        .control-buttons {
          display: flex;
          gap: 10px;
          flex-wrap: wrap;
          
          .el-button {
            flex: 1;
            min-width: 120px;
            border-radius: 8px;
            font-weight: bold;
            
            &.el-button--primary {
              background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
              border: none;
              box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
            }
            
            &.el-button--warning {
              background: linear-gradient(135deg, #f093fb 0%, #f5576c 100%);
              border: none;
              box-shadow: 0 4px 12px rgba(245, 87, 108, 0.4);
            }
            
            &.el-button--danger {
              background: linear-gradient(135deg, #fa709a 0%, #fee140 100%);
              border: none;
              box-shadow: 0 4px 12px rgba(250, 112, 154, 0.4);
            }
            
            &:not(.is-disabled):hover {
              transform: translateY(-2px);
              box-shadow: 0 6px 16px rgba(0, 0, 0, 0.3);
            }
          }
        }
      }
    }
    
    .safety-tips-card {
      .warning-icon {
        color: #fbbf24;
        margin-right: 5px;
      }
      
      .safety-tips {
        ul {
          margin: 0;
          padding-left: 20px;
          color: var(--el-color-primary);;
          
          li {
            margin-bottom: 5px;
          }
        }
      }
    }
  }
}

// 全屏倒计时样式
.countdown-overlay {
  position: fixed;
  top: 0;
  left: 0;
  width: 100vw;
  height: 100vh;
  background: rgba(0, 0, 0, 0.8);
  display: flex;
  justify-content: center;
  align-items: center;
  z-index: 9999;
  backdrop-filter: blur(5px);
  
  .countdown-content {
    text-align: center;
    color: white;
    
    .countdown-title {
      font-size: 3rem;
      font-weight: bold;
      margin-bottom: 2rem;
      color: #667eea;
      text-shadow: 0 0 20px rgba(102, 126, 234, 0.5);
    }
    
    .countdown-number {
      font-size: 15rem;
      font-weight: bold;
      margin-bottom: 2rem;
      color: #764ba2;
      text-shadow: 0 0 30px rgba(118, 75, 162, 0.6);
      animation: pulse 1s ease-in-out infinite;
    }
    
    .countdown-subtitle {
      font-size: 2rem;
      color: #f093fb;
      text-shadow: 0 0 15px rgba(240, 147, 251, 0.5);
    }
  }
}

// 倒计时数字脉冲动画
@keyframes pulse {
  0%, 100% {
    transform: scale(1);
    opacity: 1;
  }
  50% {
    transform: scale(1.1);
    opacity: 0.8;
  }
}

// 响应式设计
@media (max-width: 768px) {
  .message-sender-container {
    padding: 10px;
    
    &::before,
    &::after {
      width: 40px;
      height: 40px;
    }
    
    .app-title {
      font-size: 24px;
    }
    
    .main-content {
      .control-buttons {
        flex-direction: column;
        
        .el-button {
          width: 100%;
        }
      }
    }
  }
  
  // 响应式倒计时样式
  .countdown-overlay {
    .countdown-content {
      .countdown-title {
        font-size: 2rem;
      }
      
      .countdown-number {
        font-size: 8rem;
      }
      
      .countdown-subtitle {
        font-size: 1.5rem;
      }
    }
  }
}
</style>
